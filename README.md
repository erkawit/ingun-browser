# IngUn Browser

เบราว์เซอร์น้ำหนักเบาสำหรับ Windows, macOS, Linux และ Android ใช้เอนจินเว็บที่มากับระบบ จึงไม่ต้องพกเอนจินของตัวเอง
และได้รับเอนจินรุ่นใหม่พร้อมกับการอัปเดตของระบบ

| ระบบ | เอนจิน | ต้องการ |
|---|---|---|
| Windows | WebView2 (Chromium) | Windows 10 หรือ 11 แบบ 64 บิต |
| macOS | WebKit (Safari) | macOS 12 ขึ้นไป ทั้ง Apple silicon และ Intel |
| Linux | WebKitGTK 4.1 | glibc 2.35 ขึ้นไป ทั้ง x64 และ ARM64 เช่น Ubuntu 22.04, Debian 12, Fedora, openSUSE และ Arch |
| Android | Android System WebView (Chromium) | Android 8 ขึ้นไป |

## ทำอะไรได้บ้าง

- แท็บ เปิดแท็บที่ปิดไปแล้วกลับมา คืนแท็บเดิมเมื่อเปิดโปรแกรม และหน้าต่างส่วนตัว
- พักแท็บที่ไม่ได้ใช้โดยอัตโนมัติเพื่อคืนหน่วยความจำ เลือกได้สามระดับ: ประหยัดสุด สมดุล หรือปิด
- บล็อกตัวติดตามและโฆษณา ปิดเป็นรายเว็บไซต์ได้
- ซ่อนโฆษณาเว็บพนันในเว็บต่างๆ และกันหน้าเว็บเปิดเว็บพนันเอง
- เตือนก่อนเข้าเว็บพนัน โดยดูจากชื่อเว็บและข้อความในหน้า ตรวจในเครื่อง เข้าต่อได้ถ้าต้องการ และปิดได้ในการตั้งค่า
- หยุดก่อนเข้าเว็บที่อยู่ในรายชื่อเว็บหลอกลวงและฟิชชิงกว่า 280,000 เว็บ รายชื่ออยู่ในแอป จึงไม่มีการส่งที่อยู่เว็บไปตรวจที่ใด
- บุ๊กมาร์ก ประวัติ ค้นหาในหน้า ซูม พิมพ์ และเต็มจอ
- ดาวน์โหลดพร้อมวงแหวนความคืบหน้าบนปุ่ม เมนู 5 ไฟล์ล่าสุด และหน้ารวมที่ค้นหาได้ (Windows, macOS และ Linux)
- บน Android หน้าดาวน์โหลดจัดกลุ่มตามวัน ค้นหาได้ แสดงความคืบหน้า และยกเลิกหรือลองใหม่ได้
- ส่งไฟล์ที่ดาวน์โหลดต่อให้แอพอื่นของ IngUn ที่ติดตั้งในเครื่องได้จากหน้าดาวน์โหลด ปิดเป็นรายแอพได้ในการตั้งค่า: เปิดโฟลเดอร์ใน IngUn Explorer แตกไฟล์ บีบอัด หรือล็อกด้วย IngUn Compress และเล่นเพลงกับวิดีโอใน IngUn Media และตรวจไฟล์ด้วย IngUn Antivirus
- เมื่อติดตั้ง IngUn Antivirus ไว้ เบราว์เซอร์จะให้ตรวจทุกไฟล์ที่ดาวน์โหลดเองและบอกผลในรายการ ไฟล์อันตรายถูกย้ายไปกักกัน (Android ลบทิ้ง) และหยุดเว็บอันตรายด้วยรายชื่อของแอพที่ใหม่กว่าด้วย การค้นหาทำในเครื่อง ไม่ส่งที่อยู่เว็บไปที่ใด
- เมื่อติดตั้ง IngUn Antivirus ไว้ เบราว์เซอร์จะสแกนทุกเว็บที่เปิด และหยุดเว็บที่แอบอ้างเป็นเว็บอื่น หน้าที่หลอกให้รันคำสั่ง และหน้าที่ขอรหัสผ่านโดยไม่เข้ารหัส ทั้งหมดตรวจในเครื่อง
- เมื่อติดตั้ง IngUn Downloader ไว้ ให้แอพดาวน์โหลดแทนได้ทุกครั้งหรือเฉพาะเมื่อเลือก และดึงวิดีโอที่ฝังในหน้าเว็บได้ เบราว์เซอร์ถามก่อนเสมอ และดาวน์โหลดเองตามเดิมเมื่อไม่อนุญาตหรือไม่มีแอพ
- เลือกให้ถามที่เก็บไฟล์ก่อนดาวน์โหลดได้ โดยเริ่มที่โฟลเดอร์ที่เลือกครั้งล่าสุด
- ถามความยินยอมก่อนเก็บรหัสผ่านและกุญแจตั้งแต่เปิดใช้ครั้งแรก เมื่อปิดภายหลังจะลบข้อมูลที่เก็บไว้ทันทีหลังผู้ใช้อ่านและยินยอม
- บัญชีในเครื่องสำหรับรหัสผ่านและกุญแจต่างๆ แบบเข้ารหัส พร้อมรหัสกู้คืนและไฟล์สำรองที่ใช้ข้ามเครื่องได้
- นำเข้าบุ๊กมาร์กและประวัติจาก Chrome, Edge, Brave, Vivaldi, Opera และ Firefox และรหัสผ่านจากไฟล์ CSV
- แท็บที่ปักหมุดโหลดไว้ล่วงหน้าและกลับมาทันที ปิดได้ในการตั้งค่า
- เปิดและพิมพ์ PDF ในตัว ตั้งเป็นโปรแกรมหลักสำหรับ PDF ได้
- หน้าพิมพ์ในตัวพร้อมตัวอย่างก่อนพิมพ์ และบันทึกเป็น PDF (Windows)
- รวม แยก ลบ และสลับหน้า PDF จากแถบภาพย่อ แล้วบันทึกเป็นไฟล์ใหม่ (Windows และ Linux)
- Capture หน้าเว็บเฉพาะส่วนที่เห็นหรือยาวจนสุดหน้า เป็น PNG หรือ PDF
- แจ้งรุ่นใหม่ที่มุมขวาบน ดาวน์โหลดและอัปเดตได้ในโปรแกรม บน Android ระบบจะให้ยืนยันก่อนติดตั้งทุกครั้ง
- ติดตั้งเว็บเป็นแอปบนหน้าจอมือถือ มีไอคอน ชื่อ และหน้าต่างของตัวเองโดยไม่มีแถบที่อยู่ ใช้ล็อกอินร่วมกับเบราว์เซอร์ (Android)
- ธีมสว่างและมืด ภาษาไทยและอังกฤษ
- คีย์ลัดแบบ Firefox บนเดสก์ท็อป

## ใช้ RAM เท่าไร

วัดบน Windows ของ GitHub Actions เมื่อ 24 ธันวาคม 2026 ด้วยโปรไฟล์ใหม่ ค่ากลางจากการวัด 3 ครั้ง (`desktop/tests/memory.py`)

| | หน้าเริ่มต้น | เปิด 5 เว็บ | PDF 100 หน้า |
|---|---|---|---|
| IngUn โหมดประหยัดสุด หลังผ่านไป 2 นาที | | 117 MB | |
| IngUn ไม่พักแท็บ | 62 MB | 385 MB | 69 MB |
| Chrome | 209 MB | 396 MB | 214 MB |
| Edge | 365 MB | 371 MB | 204 MB |
| Firefox | 350 MB | 1,284 MB | 420 MB |

แท็บที่ปักหมุดไว้ใช้ RAM เพิ่มราว 14 MB ต่อแท็บเมื่อพักแล้ว: ปักหมุด 5 เว็บเดียวกันใช้ 134 MB และขึ้นใน 0.1–0.2 วินาทีหลังคลิก
ถ้าปิดตัวเลือกนี้ใช้ 62 MB และขึ้นใน 1.4–3.6 วินาที (วัดครั้งเดียว)

เว็บที่เปิดคือ Wikipedia, GitHub, BBC News, MDN และ Hacker News หน่วยความจำส่วนใหญ่ขึ้นกับเว็บที่เปิด
โหมดประหยัดสุดใช้น้อยเพราะพักแท็บที่ไม่ได้ดูอยู่

## ข้อจำกัด

- ติดตั้งส่วนเสริมของ Firefox หรือ Chrome ไม่ได้
- ตัวติดตั้งยังไม่ได้ลงลายเซ็นดิจิทัล Windows และ macOS จึงเตือนเมื่อเปิดครั้งแรก
- แท็บที่ถูกพักจะโหลดหน้าใหม่เมื่อกลับมาเปิด ยกเว้นแท็บที่ปักหมุด ซึ่งหยุดทำงานชั่วคราวและไม่แจ้งเตือนจนกว่าจะคลิก
- หน้าพิมพ์ในตัวมีเฉพาะบน Windows ระบบอื่นใช้หน้าพิมพ์ของระบบ เครื่องมือแก้ไข PDF มีบน Windows และ Linux (บน Linux ใช้ได้กับไฟล์ในเครื่อง ส่วน PDF บนเว็บเปิดในตัวแสดงของเอนจิน)
- เมื่อเว็บสั่งพิมพ์เองด้วยปุ่มในหน้าเว็บ จะยังเปิดหน้าต่างพิมพ์ของ Windows
- Passkey ของเว็บไซต์ใช้ได้บน Windows ผ่าน Windows Hello แต่ยังใช้ไม่ได้บน macOS, Linux และ Android
- เว็บที่ติดตั้งเป็นแอปบน Android ยังส่งการแจ้งเตือนขณะปิดอยู่ไม่ได้ เพราะ WebView ของระบบไม่รองรับ
- ค้นหาข้อความใน PDF ได้บน Windows และ Linux
- บน Linux เว็บยังใช้กล้องและไมโครโฟนไม่ได้ แท็บส่วนตัวแต่ละแท็บไม่ใช้คุกกี้ร่วมกัน และแอพอื่นของ IngUn ยังไม่มีรุ่น Linux
- บน macOS ปิดเสียงแท็บไม่ได้ และแท็บส่วนตัวแต่ละแท็บไม่ใช้คุกกี้ร่วมกัน

## Development

`desktop/` is a Rust app (wry and tao) and `android/` is a Java app. Both read the lists and scripts in `shared/`.
The presentation website lives in `website/`.

```sh
# Desktop (on Linux: apt install libwebkit2gtk-4.1-dev, and python3 package/pdfium.py for PDF files)
cd desktop
cargo run
cargo test
cargo build --features testing && python3 tests/e2e.py target/debug/ingun-browser shots   # on Linux after tests/screen.sh

# Windows only: compare memory use with the other browsers that are installed
python tests/memory.py target/release/ingun-browser.exe

# Android (needs JDK 17 or later and the Android SDK)
cd android
./gradlew testDebugUnitTest assembleRelease
./gradlew connectedDebugAndroidTest   # with a device or emulator
```

GitHub Actions builds and tests all platforms for each pull request. The installers are the `windows`, `macos`, `linux-x64`,
`linux-arm64` and `android` artifacts of the run. A tag such as `v0.4.0` publishes them as a release.

### Releases and updates

Set the version in `desktop/Cargo.toml` and `android/app/build.gradle` (there also raise `versionCode`), and describe it in `desktop/package/release.json`, in Thai and English. `safe` is the
oldest version without a known security problem: apps older than that have to update before they can be used again, so raise it
only for a security fix. Then create a release with the tag `v<version>` on GitHub, marked as a pre-release. The workflow tests
everything again, adds the files and `update.json`, and makes it the latest release.

The app reads `update.json` a few seconds after it starts and then every 6 hours, with the system's curl and over HTTPS only.
It runs a downloaded file only if its size and SHA-256 match. `desktop/tests/update.py` updates an installed app for real.

On Android `Updates.java` does the same while the app is on the screen, without curl. It hands the file to Android's package
installer, which asks the user each time and refuses a file that is signed with another key. The first time, the user also has to
allow the app to install others. Versions before 0.10.0 cannot do this and need one last download by hand. `android/update.sh`
updates an installed app for real.

### The installers

`desktop/installer/` is the window people see. On Windows it carries the Inno Setup program made from `package/windows.iss`
and runs it without its own pages, so options such as `/VERYSILENT` still work. On macOS it copies the app out of its own
bundle. `cargo run --features installer --bin ingun-setup` shows the window on Linux without installing anything.

### Linux packages

`desktop/package/linux.sh` packs a built app as `.deb`, `.rpm` and `.tar.gz`. The workflow builds it on Ubuntu 22.04, the oldest system
that it supports, and then installs and opens it on the distributions listed there. The archive is for all others: its `install.sh`
installs for one user without a password. WebKitGTK comes from the distribution, and so do its security updates.

An update of a package goes through `/usr/lib/ingun-browser/update`, which runs as root after the system asked for the password and
checks the SHA-256 again. The app from the archive replaces its own file.

Web pages run in WebKit's sandbox where bubblewrap works. Ubuntu 23.10 and later let only known programs make one, so the `.deb` adds an
AppArmor profile. Where there is none, the app says so on stderr and runs pages without the sandbox.

### PDF files

On Windows and Linux the app shows PDF files with PDFium, which `python3 package/pdfium.py` (in `desktop/`) downloads and
checks before a build. It runs in a separate process with few rights. A release build for them fails without it. macOS uses
WebKit's viewer, and Android uses the system's PDF reader in an isolated process.

On Windows, PDF files inside a page, and those that a page makes itself or gets for a form, stay in the engine's viewer. Its
print button opens the app's print page, except for files with a password or limits on printing.

### Gambling advertisements and fraud sites

`shared/gambling.js` runs in each page and hides links, pictures and frames that lead to a gambling site. `gambling.txt` lists
the parts of addresses that give such a site away. The browser also asks before it opens a site with such a name, or with a
page that `shared/page.js` finds to sell gambling in Thai. Names like `word888` are too common among honest sites to count alone. `shared/crime.bin` holds 5-byte hashes of known scam, fraud and phishing
hosts. `python3 shared/crime.py FOLDER` makes it again from the public domain lists of blocklistproject, without the million
most visited sites. Run it before a release to bring the list up to date.

### Other IngUn apps

`desktop/src/addons.rs` and `Addons.java` know the other apps and which files each one takes. An app shows up by itself once it is
installed, and the user can turn it off. Nothing is sent to an app before the user presses its button.

| App | Offered for | Windows runs | macOS opens it with | Android sends |
|---|---|---|---|---|
| IngUn Explorer | every download | `IngUnExplorer.exe FOLDER` | the folder | `ingun.path`, the Download folder |
| IngUn Compress | archives | `IngUnCompress.exe FILE` | the file | `VIEW` with the file |
| | other files | `IngUnCompress.exe --compress FILE` | the file | `SEND` with the file |
| IngUn Media | music and videos | `IngUnMedia.exe FILE` or an address | the file | `VIEW` with the file or address |
| IngUn Antivirus | every download | `IngUnAntivirus.exe --scan FILE` | the file | `SEND` with the file |

On Windows the app is found through the `InstallLocation` that its installer writes for uninstalling, on macOS through the bundle
identifier `com.ingun.NAME`, and on Android through the package of the same name, whose `MainActivity` gets the file. IngUn Antivirus
uses `AppId=IngUn Antivirus` in its Inno Setup script.

IngUn Antivirus also works without a button (`desktop/src/antivirus.rs` and `Antivirus.java`). On Windows and macOS its folder has
`app.json` with the path of the program, and `defs/sites.bin`, a list like `shared/crime.bin` that is searched on the disk. After a
download the browser runs the program with `--check --take FILE` and reads one line of JSON. On Android both go through the content
provider `com.ingun.antivirus.guard`: the browser copies `/sites` at most once an hour and hands over a finished download with
`call("scan")`. It also has the rules for scanning sites that no list knows yet, as `web.json` in the folder and as `/web` from the
provider. `lookalike.rs` and `Lookalike.java` apply them: to the address before a site is opened, and to what `shared/page.js` finds
in the page once it is there. IngUn Antivirus has the same two files, and `shared/lookalike.json` has the cases that both projects
test them with, so change them together. No address leaves the browser. Only the app with the package `com.ingun.antivirus` is asked.

### IngUn Downloader

The app can take over downloads (`desktop/src/handoff.rs`, `desktop/src/app/downloader.rs` and `Handoff.java`). Both sides follow
`docs/browser-contract.md` in the `ingun-downloader` repository: the browser runs the program with `--add -` and writes one line of JSON to
it, or on Android starts `com.ingun.downloader/.HandoffActivity` for a result.

The setting `downloader` is `always`, `choose` (only what the user picks) or `no`, and empty until the user has answered the question at
the first download. It stays out of backups. Until the app has accepted a download, the browser holds its own, and any other answer, or
none, lets it go on. Private windows never hand over a download by themselves, and results of forms stay in the browser. On Android the
app gets cookies only if it is signed with the browser's key.

`shared/media.js` finds videos by the media elements and playlists of a page and its frames. On macOS, Linux and Android a playlist is only found
if its address ends in `.m3u8` or `.mpd`. Videos with copy protection are not offered.

### The account file

`desktop/src/vault.rs` and `Vault.java` read and write the same format. A random key encrypts the contents with AES-256-GCM.
The password and the recovery code each unlock that key through Argon2id (64 MiB, 3 rounds). Nothing is sent anywhere.

### Downloads on Windows

WebView2 leaves some downloads without an end, so `desktop/src/app/downloads.rs` also looks at their files. SmartScreen holds back
programs that it does not know or finds dangerous until someone answers, and WebView2 does not say so. The browser then asks whether
to keep the file. It does not turn the check off, because that would also let known malware through.

If IngUn Antivirus is there, it checks a held file instead: a clean one is kept without a question, a dangerous one goes to quarantine,
and the user is asked only about the rest. `ask_programs` in the settings brings the question back. A kept file still has the mark
that makes SmartScreen look at it when it is started.

A tab that starts with a download is closed by the engine, which reports nothing more about that download, not even whether it holds
the file back. The browser asks about every program from such a tab, also about safe ones. The engine deletes a held file by
its name when it ends, so a kept one gets another name, such as `tool (1).exe`.

### Signing the Android app

Without a key, each build is signed with a new debug key, and Android refuses to update an app signed with another key.
A release leaves the Android file out until there is a key. Create a keystore and add these repository secrets:

- `INGUN_KEYSTORE_DATA`: the keystore file in Base64
- `INGUN_KEYSTORE_PASSWORD`: its password
- `INGUN_KEY_ALIAS`: the name of the key in it
