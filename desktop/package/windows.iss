; Inno Setup script. Build with: iscc /DVersion=0.1.0 windows.iss
[Setup]
AppId={{6F0E0E7C-6C0B-4E57-9C51-6E1F7B1B5A11}
AppName=IngUn Browser
AppVersion={#Version}
AppPublisher=erkawit
AppPublisherURL=https://github.com/erkawit/ingun-browser
DefaultDirName={autopf}\IngUn Browser
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=commandline
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.17763
; The window in ..\installer carries this program and runs it without its own pages. They only
; appear where that window cannot, which is without WebView2.
OutputDir=..\..\stage
OutputBaseFilename=setup
WizardImageFile=..\..\assets\wizard.bmp
WizardSmallImageFile=..\..\assets\wizard-small.bmp
SetupIconFile=..\..\assets\icon.ico
UninstallDisplayIcon={app}\IngUnBrowser.exe
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
CloseApplications=yes

[Files]
Source: "..\..\dist\IngUnBrowser.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\vendor\PDFIUM-LICENSES.txt"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\IngUn Browser"; Filename: "{app}\IngUnBrowser.exe"
Name: "{autodesktop}\IngUn Browser"; Filename: "{app}\IngUnBrowser.exe"; Tasks: desktopicon

[Tasks]
Name: desktopicon; Description: "{cm:CreateDesktopIcon}"

[Registry]
; Lists the app in Windows Settings as a browser that can be made the default.
Root: HKA; Subkey: "Software\RegisteredApplications"; ValueType: string; ValueName: "IngUn Browser"; ValueData: "Software\Clients\StartMenuInternet\IngUn Browser\Capabilities"; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Clients\StartMenuInternet\IngUn Browser"; ValueType: string; ValueData: "IngUn Browser"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Clients\StartMenuInternet\IngUn Browser\DefaultIcon"; ValueType: string; ValueData: "{app}\IngUnBrowser.exe,0"
Root: HKA; Subkey: "Software\Clients\StartMenuInternet\IngUn Browser\shell\open\command"; ValueType: string; ValueData: """{app}\IngUnBrowser.exe"""
Root: HKA; Subkey: "Software\Clients\StartMenuInternet\IngUn Browser\Capabilities"; ValueType: string; ValueName: "ApplicationName"; ValueData: "IngUn Browser"
Root: HKA; Subkey: "Software\Clients\StartMenuInternet\IngUn Browser\Capabilities"; ValueType: string; ValueName: "ApplicationDescription"; ValueData: "Lightweight web browser"
Root: HKA; Subkey: "Software\Clients\StartMenuInternet\IngUn Browser\Capabilities"; ValueType: string; ValueName: "ApplicationIcon"; ValueData: "{app}\IngUnBrowser.exe,0"
Root: HKA; Subkey: "Software\Clients\StartMenuInternet\IngUn Browser\Capabilities\URLAssociations"; ValueType: string; ValueName: "http"; ValueData: "IngUnBrowserURL"
Root: HKA; Subkey: "Software\Clients\StartMenuInternet\IngUn Browser\Capabilities\URLAssociations"; ValueType: string; ValueName: "https"; ValueData: "IngUnBrowserURL"
Root: HKA; Subkey: "Software\Clients\StartMenuInternet\IngUn Browser\Capabilities\FileAssociations"; ValueType: string; ValueName: ".html"; ValueData: "IngUnBrowserURL"
Root: HKA; Subkey: "Software\Clients\StartMenuInternet\IngUn Browser\Capabilities\FileAssociations"; ValueType: string; ValueName: ".htm"; ValueData: "IngUnBrowserURL"
Root: HKA; Subkey: "Software\Clients\StartMenuInternet\IngUn Browser\Capabilities\FileAssociations"; ValueType: string; ValueName: ".pdf"; ValueData: "IngUnBrowserPDF"
Root: HKA; Subkey: "Software\Classes\IngUnBrowserURL"; ValueType: string; ValueData: "IngUn Browser Document"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\IngUnBrowserURL"; ValueType: string; ValueName: "URL Protocol"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\IngUnBrowserURL\DefaultIcon"; ValueType: string; ValueData: "{app}\IngUnBrowser.exe,0"
Root: HKA; Subkey: "Software\Classes\IngUnBrowserURL\shell\open\command"; ValueType: string; ValueData: """{app}\IngUnBrowser.exe"" ""%1"""
Root: HKA; Subkey: "Software\Classes\IngUnBrowserPDF"; ValueType: string; ValueData: "PDF Document"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\IngUnBrowserPDF\DefaultIcon"; ValueType: string; ValueData: "{app}\IngUnBrowser.exe,0"
Root: HKA; Subkey: "Software\Classes\IngUnBrowserPDF\shell\open\command"; ValueType: string; ValueData: """{app}\IngUnBrowser.exe"" ""%1"""
; Offers the app under "Open with" for PDF files.
Root: HKA; Subkey: "Software\Classes\.pdf\OpenWithProgids"; ValueType: string; ValueName: "IngUnBrowserPDF"; ValueData: ""; Flags: uninsdeletevalue

[Code]
{ Tells the window how far the installation is. }
procedure CurInstallProgressChanged(CurProgress, MaxProgress: Integer);
var
  Path: String;
begin
  Path := ExpandConstant('{param:PROGRESS|}');
  if (Path <> '') and (MaxProgress > 0) then
    SaveStringToFile(Path, IntToStr(Round(100.0 * CurProgress / MaxProgress)), False);
end;

[Run]
Filename: "{app}\IngUnBrowser.exe"; Description: "{cm:LaunchProgram,IngUn Browser}"; Flags: nowait postinstall skipifsilent
