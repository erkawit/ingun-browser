package com.erkawit.ingunbrowser;

import android.annotation.TargetApi;
import android.app.Activity;
import android.content.SharedPreferences;
import android.hardware.biometrics.BiometricManager;
import android.hardware.biometrics.BiometricPrompt;
import android.os.Build;
import android.os.CancellationSignal;
import android.security.keystore.KeyGenParameterSpec;
import android.security.keystore.KeyProperties;
import android.util.Log;
import java.nio.charset.StandardCharsets;
import java.security.GeneralSecurityException;
import java.security.KeyStore;
import java.util.Base64;
import java.util.function.Consumer;
import javax.crypto.Cipher;
import javax.crypto.KeyGenerator;
import javax.crypto.SecretKey;
import javax.crypto.spec.GCMParameterSpec;

/**
 * Keeps the device's secret for the account. A key in the phone's secure hardware encrypts it, and that
 * key works only right after a fingerprint or face was accepted. A new fingerprint makes the key useless.
 */
@TargetApi(30)
final class Fingerprint {
    static final String SETTING = "device_secret";
    private static final String KEY = "account";

    private Fingerprint() {}

    static void forget() {
        try {
            java.security.KeyStore keys = java.security.KeyStore.getInstance("AndroidKeyStore");
            keys.load(null);
            keys.deleteEntry(KEY);
        } catch (java.security.GeneralSecurityException | java.io.IOException e) {
            android.util.Log.w("IngUn", "could not delete the fingerprint key", e);
        }
    }

    static boolean available(Activity activity) {
        return Build.VERSION.SDK_INT >= 30
            && activity.getSystemService(BiometricManager.class).canAuthenticate(BiometricManager.Authenticators.BIOMETRIC_STRONG) == BiometricManager.BIOMETRIC_SUCCESS;
    }

    /** Makes a new secret and hands it over once the user has confirmed it. */
    static void create(Activity activity, SharedPreferences settings, Consumer<String> done) {
        try {
            KeyGenerator generator = KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, "AndroidKeyStore");
            generator.init(new KeyGenParameterSpec.Builder(KEY, KeyProperties.PURPOSE_ENCRYPT | KeyProperties.PURPOSE_DECRYPT)
                .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
                .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
                .setKeySize(256)
                .setUserAuthenticationRequired(true)
                .setUserAuthenticationParameters(0, KeyProperties.AUTH_BIOMETRIC_STRONG)
                .build());
            Cipher cipher = Cipher.getInstance("AES/GCM/NoPadding");
            cipher.init(Cipher.ENCRYPT_MODE, generator.generateKey());
            ask(activity, cipher, ready -> {
                String secret = Base64.getEncoder().encodeToString(Vault.random(32));
                String sealed = Base64.getEncoder().encodeToString(ready.doFinal(secret.getBytes(StandardCharsets.UTF_8)));
                settings.edit().putString(SETTING, Base64.getEncoder().encodeToString(ready.getIV()) + ":" + sealed).apply();
                done.accept(secret);
            });
        } catch (GeneralSecurityException | RuntimeException e) {
            Log.w("IngUn", "no key", e);
        }
    }

    /** Hands over the secret. Returns false if it cannot be used any more. */
    static boolean read(Activity activity, SharedPreferences settings, Consumer<String> done) {
        String[] parts = settings.getString(SETTING, "").split(":");
        if (parts.length != 2 || !available(activity)) return false;
        try {
            KeyStore keys = KeyStore.getInstance("AndroidKeyStore");
            keys.load(null);
            Cipher cipher = Cipher.getInstance("AES/GCM/NoPadding");
            cipher.init(Cipher.DECRYPT_MODE, (SecretKey) keys.getKey(KEY, null), new GCMParameterSpec(128, Base64.getDecoder().decode(parts[0])));
            ask(activity, cipher, ready -> done.accept(new String(ready.doFinal(Base64.getDecoder().decode(parts[1])), StandardCharsets.UTF_8)));
            return true;
        } catch (GeneralSecurityException | java.io.IOException | RuntimeException e) {
            Log.w("IngUn", "the key is gone", e);
            return false;
        }
    }

    private interface Use {
        void with(Cipher cipher) throws GeneralSecurityException;
    }

    private static void ask(Activity activity, Cipher cipher, Use use) {
        new BiometricPrompt.Builder(activity)
            .setTitle(activity.getString(R.string.account_unlock))
            .setAllowedAuthenticators(BiometricManager.Authenticators.BIOMETRIC_STRONG)
            .setNegativeButton(activity.getString(R.string.cancel), activity.getMainExecutor(), (d, w) -> {})
            .build()
            .authenticate(new BiometricPrompt.CryptoObject(cipher), new CancellationSignal(), activity.getMainExecutor(), new BiometricPrompt.AuthenticationCallback() {
                @Override
                public void onAuthenticationSucceeded(BiometricPrompt.AuthenticationResult result) {
                    try {
                        use.with(result.getCryptoObject().getCipher());
                    } catch (GeneralSecurityException e) {
                        Log.w("IngUn", "the key did not work", e);
                    }
                }
            });
    }
}
