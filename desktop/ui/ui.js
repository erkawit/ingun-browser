'use strict';
const $ = id => document.getElementById(id);
const post = (c, more) => window.ipc.postMessage(JSON.stringify({ c, ...more }));

const TEXT = {
  newTab: ['แท็บใหม่', 'New tab'], back: ['ย้อนกลับ', 'Back'], fwd: ['ไปข้างหน้า', 'Forward'],
  reload: ['โหลดใหม่', 'Reload'], stop: ['หยุดโหลด', 'Stop'], home: ['หน้าแรก', 'Home'], menu: ['เมนู', 'Menu'],
  bookmark: ['บันทึกหน้านี้เป็นบุ๊กมาร์ก', 'Bookmark this page'], unbookmark: ['ลบบุ๊กมาร์กของหน้านี้', 'Remove this bookmark'],
  capture: ['Capture หน้าเว็บ', 'Capture page'], capturing: ['กำลังเก็บภาพหน้าเว็บ…', 'Capturing the page…'], captured: ['บันทึกแล้ว', 'Saved'], captureFailed: ['เก็บภาพหน้านี้ไม่สำเร็จ', 'This page could not be captured'], open: ['เปิด', 'Open'], pdfLocked: ['ไฟล์ PDF นี้มีรหัสผ่าน', 'This PDF is protected by a password'], pdfWrong: ['รหัสผ่านไม่ถูกต้อง', 'Wrong password'], pdfBroken: ['เปิดไฟล์ PDF นี้ไม่ได้', 'This PDF could not be opened'], pdfPage: ['หน้า', 'Page'], pdfFit: ['พอดีความกว้าง', 'Fit width'], pdfSave: ['บันทึกลงโฟลเดอร์ดาวน์โหลด', 'Save to the download folder'], pdfNone: ['ไม่พบ', 'None'], zoomIn: ['ขยาย', 'Zoom in'], zoomOut: ['ย่อ', 'Zoom out'], close: ['ปิด', 'Close'],
  print: ['พิมพ์', 'Print'], downloads: ['ดาวน์โหลด', 'Downloads'], bookmarks: ['บุ๊กมาร์ก', 'Bookmarks'], history: ['ประวัติ', 'History'], settings: ['การตั้งค่า', 'Settings'],
  zoomReset: ['กลับเป็นขนาดปกติ', 'Reset zoom'], private: ['ส่วนตัว', 'Private'],
  address: ['ค้นหาหรือพิมพ์ที่อยู่เว็บ', 'Search or enter an address'],
  findPlaceholder: ['ค้นหาในหน้านี้', 'Find in page'], findPrev: ['ก่อนหน้า', 'Previous'], findNext: ['ถัดไป', 'Next'], closeFind: ['ปิดการค้นหา', 'Close find'],
  shieldOn: ['กำลังบล็อกโฆษณาและตัวติดตามในเว็บนี้ คลิกเพื่ออนุญาต', 'Blocking ads and trackers here. Click to allow them'],
  shieldOff: ['เว็บนี้แสดงโฆษณาและตัวติดตามได้ คลิกเพื่อบล็อก', 'Ads and trackers are allowed here. Click to block them'],
  secure: ['การเชื่อมต่อเข้ารหัส', 'The connection is encrypted'], insecure: ['การเชื่อมต่อไม่เข้ารหัส อย่ากรอกรหัสผ่านหรือข้อมูลบัตร', 'Not encrypted. Do not enter passwords or card details'],
  asleep: ['แท็บนี้พักอยู่เพื่อประหยัด RAM คลิกเพื่อเปิด', 'Asleep to save memory. Click to open'],
  mute: ['ปิดเสียง', 'Mute'], unmute: ['เปิดเสียง', 'Unmute'], closeTab: ['ปิดแท็บ', 'Close tab'],
  searchFor: ['ค้นหา', 'Search'], goTo: ['ไปที่', 'Go to'],
  privateNote: ['หน้าต่างนี้ไม่บันทึกประวัติ และจะลบคุกกี้เมื่อคุณปิดหน้าต่าง ไฟล์ที่ดาวน์โหลดและบุ๊กมาร์กยังอยู่ ผู้ให้บริการอินเทอร์เน็ตและเว็บที่คุณเปิดยังเห็นการใช้งานได้', 'This window keeps no history and deletes its cookies when you close it. Downloaded files and bookmarks stay. Your internet provider and the sites you open can still see your activity.'],
  privateTitle: ['หน้าต่างส่วนตัว', 'Private window'],
  crash: ['หน้านี้หยุดทำงาน', 'This page stopped working'], crashNote: ['แท็บอื่นยังใช้งานได้ตามปกติ', 'Your other tabs are not affected.'],
  error: ['เปิดหน้านี้ไม่ได้', 'This page could not be opened'], errorNote: ['ตรวจสอบที่อยู่เว็บและการเชื่อมต่ออินเทอร์เน็ต แล้วลองอีกครั้ง', 'Check the address and your internet connection, then try again.'],
  retry: ['ลองอีกครั้ง', 'Try again'], unknown: ['ไม่พบหน้านี้ใน IngUn Browser', 'IngUn Browser has no such page'],
  searchHistory: ['ค้นหาประวัติ', 'Search history'], noHistory: ['ไม่มีประวัติ', 'No history'], noBookmarks: ['ยังไม่มีบุ๊กมาร์ก กดรูปดาวในช่องที่อยู่เพื่อบันทึกหน้าเว็บ', 'No bookmarks yet. Click the star in the address bar to save a page'], noDownloads: ['ยังไม่มีไฟล์ที่ดาวน์โหลด', 'No downloads yet'],
  remove: ['ลบ', 'Remove'], rename: ['แก้ชื่อ', 'Rename'], show: ['เปิดโฟลเดอร์', 'Show in folder'], import: ['นำเข้า', 'Import'], export: ['ส่งออก', 'Export'],
  active: ['กำลังดาวน์โหลด', 'Downloading'], done: ['เสร็จแล้ว', 'Done'], failed: ['ไม่สำเร็จ', 'Failed'], missing: ['ไฟล์ถูกย้ายหรือลบแล้ว', 'File moved or deleted'],
  held: ['รอคำตอบ', 'Waiting for you'], keepFile: ['เก็บไฟล์', 'Keep'], dropFile: ['ลบไฟล์', 'Delete'],
  heldNote: ['Windows อาจไม่รู้จักไฟล์นี้หรือเห็นว่าอันตราย เก็บไว้เฉพาะเมื่อเชื่อถือที่มา', 'Windows may not know this file, or may find it dangerous. Keep it only if you trust where it is from.'],
  stopped: ['ยกเลิกแล้ว', 'Canceled'], unlist: ['เอาออกจากรายการ', 'Remove from the list'], stopDownload: ['ยกเลิกการดาวน์โหลด', 'Cancel download'], allDownloads: ['ดูรายการดาวน์โหลดทั้งหมด', 'Show all downloads'], recentDownloads: ['ดาวน์โหลดล่าสุด', 'Recent downloads'],
  findDownload: ['ค้นหาชื่อไฟล์หรือเว็บ', 'Search files or sites'], clearList: ['ล้างรายการ', 'Clear list'], clearListNote: ['ล้างเฉพาะรายการ ไฟล์ยังอยู่ในเครื่อง', 'Only clears the list. Files stay on your computer'], notFound: ['ไม่พบไฟล์ที่ค้นหา', 'No matching files'],
  noDownloadsNote: ['ไฟล์ที่คุณดาวน์โหลดจะแสดงที่นี่', 'Files you download appear here'], ofAll: ['จาก', 'of'], left: ['เหลืออีก', 'left:'], seconds: ['วินาที', 'sec'], minutes: ['นาที', 'min'], hours: ['ชั่วโมง', 'hr'],
  clearHistory: ['ล้างประวัติ', 'Clear history'], today: ['วันนี้', 'Today'], yesterday: ['เมื่อวาน', 'Yesterday'],
  look: ['การแสดงผล', 'Appearance'], theme: ['ธีม', 'Theme'], system: ['ตามระบบ', 'Match system'], light: ['สว่าง', 'Light'], dark: ['มืด', 'Dark'],
  lang: ['ภาษา', 'Language'], bar: ['แสดงแถบบุ๊กมาร์ก', 'Show bookmarks bar'],
  speed: ['ความเร็วและ RAM', 'Speed and memory'], memory: ['พักแท็บที่ไม่ได้ใช้', 'Put unused tabs to sleep'],
  memoryNote: ['แท็บที่พักจะคืน RAM และโหลดใหม่เมื่อคลิก แท็บที่กำลังเล่นเสียงหรือมีข้อความที่พิมพ์ค้างไว้จะไม่ถูกพัก', 'A sleeping tab gives its memory back and reloads when you click it. Tabs that play sound or hold text you typed stay awake.'],
  readyPins: ['เตรียมแท็บที่ปักหมุดไว้ให้พร้อม', 'Keep pinned tabs ready'], readyPinsNote: ['โหลดแท็บที่ปักหมุดตั้งแต่เปิดโปรแกรม แล้วหยุดไว้ใน RAM เมื่อไม่ได้ใช้ คลิกแล้วขึ้นทันที แต่ใช้ RAM เพิ่มตามจำนวนแท็บ', 'Loads pinned tabs at the start and pauses them in memory while unused. They open at once, but each one uses memory.'],
  max: ['ประหยัดที่สุด', 'Save the most'], maxNote: ['พักหลังไม่ใช้ 1 นาที', 'After 1 minute unused'], balanced: ['สมดุล', 'Balanced'], balancedNote: ['พักหลังไม่ใช้ 5 นาที', 'After 5 minutes unused'], off: ['ไม่พักแท็บ', 'Never'], offNote: ['ทุกแท็บทำงานตลอด', 'Every tab keeps working'],
  barNote: ['แสดงบุ๊กมาร์กใต้ช่องที่อยู่', 'Shows bookmarks under the address bar'], restoreNote: ['กลับมาทำงานต่อจากครั้งก่อน', 'Carry on where you left off'], tagline: ['เบราว์เซอร์ที่เบา ลื่น และเก็บข้อมูลไว้ในเครื่องของคุณ', 'A light, smooth browser that keeps your data on your own device'], defaultNote: ['เปิดลิงก์จากโปรแกรมอื่นใน IngUn เสมอ', 'Open links from other apps in IngUn'],
  browsing: ['การใช้งาน', 'Browsing'], engine: ['เครื่องมือค้นหา', 'Search engine'], homepage: ['หน้าแรก', 'Home page'], homepageNote: ['เว้นว่างเพื่อใช้หน้าเริ่มต้นของ IngUn', 'Leave empty for the IngUn start page'],
  restore: ['เปิดแท็บเดิมเมื่อเริ่มโปรแกรม', 'Reopen my tabs on start'], downloadDir: ['โฟลเดอร์ดาวน์โหลด', 'Download folder'], askWhere: ['ถามที่เก็บไฟล์ก่อนดาวน์โหลด', 'Ask where to save each file'], askWhereNote: ['เริ่มที่โฟลเดอร์ที่เลือกครั้งล่าสุด โฟลเดอร์ดาวน์โหลดด้านบนไม่เปลี่ยนตาม', 'Starts in the folder you chose last. The download folder above stays the same'], choose: ['เลือก…', 'Choose…'],
  askPrograms: ['ถามทุกครั้งก่อนเก็บโปรแกรมที่ Windows ไม่รู้จัก', 'Always ask before keeping programs that Windows does not know'], askProgramsNote: ['เมื่อปิดไว้ IngUn Antivirus จะตรวจแล้วเก็บไฟล์ที่ไม่พบอันตรายให้เอง ถ้าไม่ได้ติดตั้งหรือตรวจไม่ได้จะยังถาม', 'When this is off, IngUn Antivirus checks the file and keeps it if it finds no threat. You are still asked if it is not installed or cannot check.'],
  gambling: ['เตือนก่อนเข้าเว็บพนัน', 'Warn before gambling sites'], gamblingNote: ['หยุดก่อนเปิดเว็บที่ชื่อหรือหน้าเว็บบอกว่าเป็นเว็บพนัน และเข้าต่อได้ถ้าต้องการ ตรวจในเครื่องนี้', 'Stops before sites whose name or page shows gambling, with a way to go on. Checked on this computer.'],
  privacy: ['ความเป็นส่วนตัว', 'Privacy'], block: ['บล็อกโฆษณาและตัวติดตาม', 'Block ads and trackers'], blockNote: ['ช่วยให้เว็บโหลดเร็วขึ้นและใช้ RAM น้อยลง ปิดเฉพาะบางเว็บได้ที่รูปโล่', 'Pages load faster and use less memory. Use the shield button to turn it off for one site.'],
  account: ['บัญชีและรหัสผ่าน', 'Account and passwords'], fillLogin: ['กรอกรหัสผ่านที่บันทึกไว้', 'Fill in a saved password'], openAccount: ['เปิดหน้าบัญชี', 'Open account'],
  accountLead: ['บัญชีนี้อยู่ในเครื่องนี้เท่านั้น ใช้เก็บรหัสผ่านและกุญแจต่างๆ แบบเข้ารหัส ไม่มีการส่งไปที่เซิร์ฟเวอร์ใด', 'This account exists only on this computer. It keeps passwords and keys encrypted and sends nothing to any server.'],
  create: ['สร้างบัญชี', 'Create account'], restoreAccount: ['กู้คืนจากไฟล์สำรอง', 'Restore from a backup'], accountName: ['ชื่อบัญชี', 'Account name'],
  password: ['รหัสผ่าน', 'Password'], master: ['รหัสผ่านของบัญชี', 'Account password'], masterNote: ['อย่างน้อย 10 ตัวอักษร วลีที่จำง่ายและยาวปลอดภัยกว่ารหัสสั้นๆ', 'At least 10 characters. A long phrase you can remember is safer than a short password.'], again: ['พิมพ์รหัสผ่านอีกครั้ง', 'Repeat the password'],
  newMaster: ['รหัสผ่านใหม่', 'New password'], oldMaster: ['รหัสผ่านปัจจุบัน', 'Current password'],
  short: ['รหัสผ่านต้องมีอย่างน้อย 10 ตัวอักษร', 'The password needs at least 10 characters'], differ: ['รหัสผ่านสองช่องไม่ตรงกัน', 'The two passwords differ'],
  wrong: ['รหัสผ่านหรือรหัสกู้คืนไม่ถูกต้อง', 'Wrong password or recovery code'], format: ['ไฟล์นี้ไม่ใช่ไฟล์สำรองของ IngUn หรือไฟล์เสียหาย', 'Not an IngUn backup, or the file is damaged'], sysError: ['ทำรายการไม่สำเร็จ ลองอีกครั้ง', 'That did not work. Try again'],
  site: ['เว็บไซต์', 'Website'], badSite: ['ที่อยู่เว็บไม่ถูกต้อง', 'Not a valid address'], badSecret: ['ใส่รหัสผ่านหรือกุญแจก่อน', 'Enter the password or key'],
  codeTitle: ['เก็บรหัสกู้คืนนี้ไว้นอกเครื่อง', 'Keep this recovery code away from this computer'],
  codeLead: ['ถ้าลืมรหัสผ่าน รหัสนี้เป็นทางเดียวที่จะเปิดบัญชีได้ จดลงกระดาษหรือเก็บในที่ปลอดภัย รหัสนี้แสดงครั้งเดียว', 'If you forget the password, this code is the only way in. Write it down or keep it somewhere safe. It is shown only once.'],
  codeCheck: ['พิมพ์ 4 ตัวสุดท้ายเพื่อยืนยันว่าเก็บแล้ว', 'Type the last 4 characters to confirm you kept it'], codeWrong: ['ยังไม่ตรงกับ 4 ตัวสุดท้าย', 'Does not match the last 4 characters'], confirm: ['ยืนยัน', 'Confirm'],
  copy: ['คัดลอก', 'Copy'], copied: ['คัดลอกแล้ว จะลบออกจากคลิปบอร์ดใน 30 วินาที', 'Copied. It leaves the clipboard in 30 seconds'], reveal: ['แสดง', 'Show'],
  unlock: ['ปลดล็อก', 'Unlock'], lock: ['ล็อก', 'Lock'], useCode: ['ลืมรหัสผ่าน ใช้รหัสกู้คืน', 'Forgot it? Use the recovery code'], usePassword: ['ใช้รหัสผ่าน', 'Use the password'], code: ['รหัสกู้คืน', 'Recovery code'], hello: ['ใช้ Windows Hello', 'Use Windows Hello'],
  setPassword: ['คุณเข้ามาด้วยรหัสกู้คืน ตั้งรหัสผ่านใหม่ได้เลย', 'You came in with the recovery code. You can set a new password now'],
  file: ['ไฟล์สำรอง (.ingun)', 'Backup file (.ingun)'], restore1: ['ใช้ไฟล์สำรองกับรหัสผ่านหรือรหัสกู้คืนของบัญชีเดิม รหัสผ่าน บุ๊กมาร์ก และการตั้งค่าจะกลับมา', 'Use the backup with the old password or recovery code. Passwords, bookmarks and settings come back.'],
  noBackup: ['ยังไม่มีไฟล์สำรอง ถ้าล้างเครื่องตอนนี้ข้อมูลในบัญชีจะหาย เลือกโฟลเดอร์ใน USB หรือ OneDrive, Google Drive แล้ว IngUn จะอัปเดตไฟล์ที่เข้ารหัสให้เองทุกครั้งที่มีการเปลี่ยนแปลง', 'There is no backup yet. If this computer is wiped, the account is lost. Choose a folder on a USB drive, OneDrive or Google Drive, and IngUn keeps an encrypted file there up to date.'],
  backup: ['ไฟล์สำรองที่เข้ารหัส', 'Encrypted backup'], pickBackup: ['เลือกโฟลเดอร์สำรอง…', 'Choose a backup folder…'], backupBroken: ['เขียนไฟล์สำรองไม่ได้ ตรวจว่าโฟลเดอร์หรือ USB ยังอยู่', 'The backup could not be written. Check that the folder or USB drive is still there'],
  addLogin: ['เพิ่มรหัสผ่าน', 'Add password'], addKey: ['เพิ่มกุญแจ', 'Add key'], searchEntries: ['ค้นหาในบัญชี', 'Search the account'], noEntries: ['ยังไม่มีรหัสผ่าน เมื่อคุณเข้าสู่ระบบในเว็บ IngUn จะถามว่าต้องการบันทึกไหม', 'Nothing saved yet. When you sign in to a site, IngUn asks whether to save the password.'],
  keyName: ['ชื่อกุญแจ เช่น API key ของ Vercel', 'Key name, such as Vercel API key'], key: ['กุญแจ', 'Key'], user: ['ชื่อผู้ใช้หรืออีเมล', 'User name or email'], note: ['บันทึกช่วยจำ', 'Note'], keep: ['เว้นว่างเพื่อใช้ค่าเดิม', 'Leave empty to keep the current one'], generate: ['สุ่มรหัส', 'Generate'], save: ['บันทึก', 'Save'], cancel: ['ยกเลิก', 'Cancel'], change: ['แก้ไข', 'Edit'],
  importCsv: ['นำเข้ารหัสผ่านจากไฟล์ CSV', 'Import passwords from a CSV file'], importCsvNote: ['ส่งออกจาก Chrome ที่ chrome://password-manager/settings, Edge ที่ edge://wallet/passwords หรือ Firefox ที่ about:logins แล้วเลือกไฟล์ที่นี่ เบราว์เซอร์เหล่านี้ไม่ยอมให้โปรแกรมอื่นอ่านรหัสผ่านโดยตรง', 'Export it from chrome://password-manager/settings, edge://wallet/passwords or about:logins in Firefox, then choose the file here. Those browsers do not let other programs read passwords directly.'],
  csvDone: ['รหัสผ่านเข้ามาแล้ว ลบไฟล์ CSV ทิ้งด้วย เพราะใครเปิดก็อ่านได้', 'Passwords imported. Delete the CSV file now, because anyone who opens it can read them'],
  helloSet: ['ปลดล็อกด้วย Windows Hello', 'Unlock with Windows Hello'], helloNote: ['ใบหน้า ลายนิ้วมือ หรือ PIN ของเครื่องนี้', 'Face, fingerprint or PIN of this computer'],
  changeMaster: ['เปลี่ยนรหัสผ่านของบัญชี', 'Change the account password'], newCode: ['สร้างรหัสกู้คืนใหม่', 'Make a new recovery code'], newCodeNote: ['รหัสเดิมจะใช้กับบัญชีนี้ไม่ได้อีก แต่ยังเปิดไฟล์สำรองเก่าได้', 'The old code stops working here, but still opens older backups.'], deleteAccount: ['ลบบัญชีออกจากเครื่องนี้', 'Delete the account from this computer'], deleteNote: ['รหัสผ่านทั้งหมดในเครื่องนี้จะหายไป ไฟล์สำรองยังอยู่', 'All passwords on this computer are deleted. The backup file stays.'], neverSites: ['เว็บที่ไม่ให้บันทึกรหัสผ่าน', 'Sites that never save passwords'], accountDone: ['เปลี่ยนแล้ว', 'Changed'],
  askSave: ['บันทึกรหัสผ่านของ', 'Save the password for'], askUpdate: ['อัปเดตรหัสผ่านของ', 'Update the password for'], askUnlock: ['ปลดล็อกบัญชีเพื่อกรอกรหัสผ่าน', 'Unlock the account to fill in the password'], askWhich: ['เลือกบัญชีที่จะกรอก', 'Choose a login to fill in'], askNone: ['ยังไม่มีรหัสผ่านของเว็บนี้', 'No password saved for this site'], never: ['ไม่บันทึกของเว็บนี้', 'Never for this site'], notNow: ['ไม่ใช่ตอนนี้', 'Not now'],
  importFrom: ['นำเข้าจากเบราว์เซอร์อื่น', 'Import from another browser'], importNote: ['บุ๊กมาร์กและประวัติ', 'Bookmarks and history'], importNone: ['ไม่พบเบราว์เซอร์อื่นในเครื่องนี้ นำเข้าไฟล์บุ๊กมาร์กได้ในหน้าบุ๊กมาร์ก', 'No other browser found on this computer. You can import a bookmarks file on the bookmarks page.'], importStart: ['ย้ายมาจากเบราว์เซอร์อื่น? นำเข้าบุ๊กมาร์กและประวัติได้เลย', 'Coming from another browser? Bring your bookmarks and history along.'], importPass: ['นำเข้ารหัสผ่าน', 'Import passwords'], imported: ['นำเข้าแล้ว', 'Imported'],
  clearAll: ['ล้างข้อมูลการท่องเว็บ', 'Clear browsing data'], clearNote: ['ลบประวัติ รายการดาวน์โหลด คุกกี้ และแคช คุณจะออกจากระบบทุกเว็บ', 'Deletes history, the download list, cookies and cache. You will be signed out of all sites.'], clearNow: ['ล้างข้อมูล', 'Clear data'], sure: ['กดอีกครั้งเพื่อยืนยัน', 'Click again to confirm'], cleared: ['ล้างแล้ว', 'Cleared'],
  crime: ['หยุดไว้ก่อน เว็บนี้อยู่ในรายชื่อเว็บหลอกลวง', 'Stopped. This site is on a list of fraud sites'],
  crimeNote: ['มีรายงานว่าเว็บนี้ใช้หลอกเอาเงิน รหัสผ่าน หรือข้อมูลส่วนตัว IngUn ยังไม่ได้เปิดเว็บและไม่ได้ส่งข้อมูลใดไป', 'It was reported for taking money, passwords or personal data by deceit. IngUn did not open it and sent nothing to it.'],
  leaveCrime: ['ออกจากหน้านี้', 'Leave this page'], passCrime: ['รายชื่ออาจผิดได้ เข้าเว็บนี้เฉพาะครั้งนี้', 'The list can be wrong. Open the site this time'],
  crime_fake: ['หยุดไว้ก่อน เว็บนี้อาจแอบอ้างเป็น', 'Stopped. This site may only pretend to be'], crime_fake_n: ['ชื่อหรือหน้าตาของเว็บนี้เลียนแบบเว็บที่คนรู้จัก แต่ที่อยู่ไม่ใช่ของจริง อย่ากรอกรหัสผ่าน รหัส OTP หรือเลขบัตร', 'Its name or page imitates a site that people know, but the address is not the real one. Do not enter passwords, codes or card numbers.'],
  crime_command: ['หยุดไว้ก่อน เว็บนี้หลอกให้รันคำสั่งในเครื่อง', 'Stopped. This site wants you to run a command'], crime_command_n: ['เว็บจริงไม่เคยให้วางคำสั่งใน Windows หรือ Terminal เพื่อยืนยันว่าเป็นคน คำสั่งแบบนี้ติดตั้งโปรแกรมขโมยข้อมูล', 'Honest sites never ask you to paste a command into Windows or a terminal to prove that you are human. Such commands install programs that steal data.'],
  crime_open: ['หยุดไว้ก่อน เว็บนี้ขอรหัสผ่านโดยไม่เข้ารหัส', 'Stopped. This site asks for a password without encryption'], crime_open_n: ['ผู้ที่อยู่ในเครือข่ายเดียวกันอ่านสิ่งที่คุณกรอกได้ เช่น ใน Wi-Fi สาธารณะ', 'Others on the same network, such as public Wi-Fi, can read what you enter.'],
  crime_plain: ['เว็บนี้ไม่เข้ารหัสการเชื่อมต่อ', 'This site does not encrypt the connection'], crime_plain_n: ['ผู้อื่นในเครือข่ายอาจอ่านหรือเปลี่ยนหน้าเว็บนี้ได้ โหมดเข้มงวดจึงหยุดไว้ก่อน', 'Others on the network could read or change this page, so strict protection stopped it.'],
  crime_number: ['เว็บนี้ไม่มีชื่อ มีแต่หมายเลข', 'This site has no name, only a number'], crime_number_n: ['เว็บทั่วไปไม่เปิดด้วยหมายเลข IP แต่เว็บอันตรายมักใช้ โหมดเข้มงวดจึงหยุดไว้ก่อน', 'Honest sites rarely open by an IP address, but dangerous ones often do, so strict protection stopped it.'],
  crime_gambling: ['หยุดไว้ก่อน เว็บนี้น่าจะเป็นเว็บพนัน', 'Stopped. This looks like a gambling site'], crime_gambling_n: ['เว็บพนันที่ไม่มีใบอนุญาตผิดกฎหมายในไทย และหลายเว็บใช้หลอกเอาเงินหรือข้อมูลส่วนตัว อย่าโอนเงินหรือกรอกเลขบัญชี', 'Gambling sites without a licence are illegal in Thailand, and many exist to take money or personal data. Do not send money or enter account numbers.'], gamblingBy: ['ตรวจในเครื่องนี้ ไม่ได้ส่งที่อยู่เว็บไปที่ใด ปิดคำเตือนนี้ได้ในการตั้งค่า', 'Checked on this device. The address was sent nowhere. You can turn this warning off in the settings.'],
  realSite: ['เว็บจริงคือ', 'The real site is'], passOdd: ['ฉันรู้จักเว็บนี้ เข้าเฉพาะครั้งนี้', 'I know this site. Open it this time'], strictCrime: ['โหมดเข้มงวดของ IngUn Antivirus ไม่ให้เข้าเว็บในรายชื่ออันตราย', 'Strict protection of IngUn Antivirus allows no way to the sites on the list.'], scannedBy: ['ตรวจในเครื่องนี้ด้วย IngUn Antivirus ไม่ได้ส่งที่อยู่เว็บไปที่ใด', 'Checked on this computer with IngUn Antivirus. The address was sent nowhere.'],
  consentTitle: ['ให้ IngUn เก็บรหัสผ่านและกุญแจของคุณไหม', 'May IngUn keep your passwords and keys?'],
  consentLead: ['IngUn จะเก็บชื่อผู้ใช้ รหัสผ่าน กุญแจ (key) และข้อมูลที่กรอกในแบบฟอร์ม ก็ต่อเมื่อคุณอนุญาตเท่านั้น', 'IngUn keeps user names, passwords, keys and what you type in forms only if you allow it.'],
  consentWhere: ['เก็บไว้ในเครื่องนี้เท่านั้น ไม่ส่งไปที่เซิร์ฟเวอร์ใด', 'They stay on this computer and are not sent to any server.'],
  consentEach: ['ถึงอนุญาตแล้ว ก็ยังถามก่อนบันทึกรหัสผ่านทุกครั้ง', 'Even then, it asks before it saves each password.'],
  consentStop: ['เปลี่ยนใจได้ทุกเมื่อในหน้าตั้งค่า แต่เมื่อปิด ข้อมูลที่เก็บไว้จะถูกลบทันทีและกู้คืนไม่ได้', 'You can change this at any time in the settings. Turning it off deletes everything kept, at once and for good.'],
  consentNo: ['ถ้าไม่อนุญาต ยังใช้งานได้ครบทุกอย่าง เพียงแต่ต้องกรอกรหัสผ่านเองทุกครั้ง', 'Without it everything else works. You just type your passwords yourself.'],
  consentRefuse: ['ไม่ให้เก็บ', 'Do not keep them'], consentAllow: ['อนุญาตให้เก็บ', 'Allow'],
  consentSetting: ['เก็บรหัสผ่านและกุญแจ', 'Keep passwords and keys'], consentSettingNote: ['เก็บในเครื่องนี้และถามก่อนบันทึกทุกครั้ง เมื่อปิดจะลบข้อมูลที่เก็บไว้ทันที', 'On this computer only, and asks before each one. Turning it off deletes what was kept at once.'],
  consentFirst: ['ตอนนี้ IngUn ไม่เก็บรหัสผ่านหรือกุญแจใดๆ ถ้าต้องการใช้บัญชี ให้อนุญาตก่อน', 'IngUn does not keep any passwords or keys now. Allow it first to use an account.'],
  consentFailed: ['ลบบัญชีไม่สำเร็จ จึงยังไม่ได้ปิดการเก็บ ลองใหม่อีกครั้ง', 'The account could not be deleted, so nothing was turned off. Try again.'],
  stopTitle: ['ปิดการเก็บและลบข้อมูลที่เก็บไว้', 'Stop keeping and delete what was kept'],
  stopLead: ['อ่านให้ครบก่อนยืนยัน เมื่อกดลบ สิ่งเหล่านี้จะเกิดขึ้นทันที', 'Read all of this first. When you confirm, this happens at once:'],
  stopAccount: ['บัญชี “{}” ถูกลบ พร้อมรหัสผ่าน กุญแจ และโน้ตทั้งหมดในบัญชี', 'The account “{}” is deleted, with all passwords, keys and notes in it.'],
  stopEngine: ['รหัสผ่านและข้อมูลแบบฟอร์มที่เบราว์เซอร์จำไว้ถูกลบ', 'Passwords and form entries that the browser remembered are deleted.'],
  stopLater: ['จะไม่มีการเสนอให้บันทึกรหัสผ่านอีก จนกว่าคุณจะเปิดใหม่', 'Saving passwords is not offered again until you turn it back on.'],
  stopForever: ['ข้อมูลที่ลบแล้วกู้คืนไม่ได้ แม้เปิดการเก็บใหม่ภายหลัง', 'What is deleted cannot be brought back, not even by turning this on again.'],
  stopBackup: ['ไฟล์สำรองที่คุณสร้างไว้จะไม่ถูกลบ อยู่ที่ {}', 'The backup file you made is not deleted. It is at {}'],
  stopNoBackup: ['คุณยังไม่มีไฟล์สำรอง ถ้ายังต้องใช้รหัสเหล่านี้ ให้ยกเลิกแล้วสร้างไฟล์สำรองในหน้าบัญชีก่อน', 'You have no backup. If you still need these passwords, cancel and make one on the account page first.'],
  stopKeeps: ['บุ๊กมาร์ก ประวัติ และเว็บที่เข้าสู่ระบบค้างไว้ไม่ได้รับผลกระทบ', 'Bookmarks, history and the sites you are signed in to are not affected.'],
  stopAgree: ['ฉันอ่านครบแล้ว และยินยอมให้ลบข้อมูลเหล่านี้ทันที', 'I have read this and agree that these are deleted now'], stopNow: ['ปิดการเก็บและลบ', 'Turn off and delete'], stopCancel: ['ยกเลิก เก็บไว้เหมือนเดิม', 'Cancel and keep them'],
  updates: ['การอัปเดต', 'Updates'], updatesNote: ['ตรวจหารุ่นใหม่ให้เองทุก 6 ชั่วโมง', 'Looks for new versions every 6 hours'], checkUpdate: ['ตรวจหาอัปเดต', 'Check for updates'], checkingUpdate: ['กำลังตรวจ…', 'Checking…'],
  updateNone: ['ใช้รุ่นล่าสุดอยู่แล้ว', 'You have the latest version'], updateFound: ['มีรุ่นใหม่', 'A new version is available'], updateOffline: ['ตรวจไม่ได้ ลองใหม่ภายหลัง', 'Could not check. Try again later'],
  newVersion: ['มีรุ่นใหม่พร้อมใช้งาน', 'A new version is here'], urgentVersion: ['ต้องอัปเดตเพื่อความปลอดภัย', 'A security update is required'], readyVersion: ['พร้อมอัปเดตแล้ว', 'Ready to update'],
  urgentNote: ['รุ่นที่คุณใช้มีช่องโหว่ที่แก้แล้วในรุ่นนี้ อัปเดตก่อนใช้งานต่อ แท็บที่เปิดอยู่จะกลับมาหลังอัปเดต', 'Your version has a security problem that this one fixes. Update to carry on. Your tabs come back afterwards'],
  readyNote: ['โปรแกรมจะปิดแล้วเปิดใหม่เอง แท็บเดิมจะกลับมา แต่ข้อความที่พิมพ์ค้างไว้ในหน้าเว็บจะหาย', 'The app closes and opens again with your tabs. Text you have not sent on a page is lost'],
  updateFailed: ['อัปเดตไม่สำเร็จ ตรวจสอบอินเทอร์เน็ตแล้วลองใหม่ หรือดาวน์โหลดเองจากเว็บ', 'The update did not work. Check your connection and try again, or get it from the website'],
  installingNote: ['กำลังอัปเดต โปรแกรมจะเปิดใหม่เองในอีกสักครู่', 'Updating. The app opens again in a moment'],
  updateNow: ['อัปเดต', 'Update'], getUpdate: ['ดาวน์โหลด', 'Download'], updatePage: ['ดาวน์โหลดจากเว็บ', 'Get it from the website'], later: ['ปิด', 'Close'], goWithout: ['ใช้ต่อโดยไม่อัปเดต', 'Go on without it'],
  loadingUpdate: ['กำลังดาวน์โหลด', 'Downloading'], fromVersion: ['คุณใช้', 'You have'],
  apps: ['แอพ IngUn', 'IngUn apps'], scan: ['ตรวจไวรัสด้วย IngUn Antivirus', 'Scan with IngUn Antivirus'], play: ['เล่นใน IngUn Media', 'Play in IngUn Media'], extract: ['แตกไฟล์ด้วย IngUn Compress', 'Unpack with IngUn Compress'], compress: ['บีบอัดหรือล็อกด้วย IngUn Compress', 'Compress or lock with IngUn Compress'],
  antivirusNote: ['สแกนทุกเว็บที่เปิด หยุดเว็บอันตรายและเว็บเลียนแบบ และตรวจทุกไฟล์ที่ดาวน์โหลดเอง', 'Scans every site you open, stops dangerous and fake ones, and checks every download by itself'],
  checking: ['IngUn Antivirus กำลังตรวจ', 'IngUn Antivirus is checking'], clean: ['ตรวจแล้ว ปลอดภัย', 'Checked, no threat'], taken: ['อันตราย ย้ายไปกักกันแล้ว', 'Threat, moved to quarantine'], threat: ['อันตราย อย่าเปิด', 'Threat, do not open'], suspicious: ['น่าสงสัย', 'Suspicious'], explorerNote: ['ปุ่มเปิดโฟลเดอร์ในหน้าดาวน์โหลดจะเปิดใน IngUn Explorer', 'The folder button of a download opens IngUn Explorer'],
  compressNote: ['แตกไฟล์ที่ดาวน์โหลด หรือบีบอัดและล็อกก่อนส่งต่อ', 'Unpacks downloads, or compresses and locks them before you send them on'], mediaNote: ['เล่นเพลงและวิดีโอที่ดาวน์โหลด', 'Plays downloaded music and videos'],
  downloaderNote: ['ดาวน์โหลดแบบแบ่งส่วน หยุดแล้วต่อได้ และเก็บวิดีโอที่ฝังในหน้าเว็บ', 'Downloads in several parts, goes on after a break, and saves videos embedded in pages'],
  downloaderAsk: ['ให้ IngUn Downloader ดาวน์โหลดไฟล์แทนเบราว์เซอร์ไหม', 'May IngUn Downloader take over downloads from the browser?'],
  downloaderShares: ['เบราว์เซอร์จะส่งที่อยู่ไฟล์ หน้าเว็บ และคุกกี้ของเว็บที่เก็บไฟล์ให้แอพในเครื่องนี้ เปลี่ยนได้ในการตั้งค่า', 'The browser gives the app on this computer the address of the file, the page and the cookies of the site with the file. You can change this in the settings.'],
  handAlways: ['ให้ดาวน์โหลดแทนทุกครั้ง', 'Always'], handChoose: ['เฉพาะเมื่อฉันเลือก', 'Only when I choose it'], handNo: ['ไม่ใช้', 'No'], handUnset: ['ถามเมื่อดาวน์โหลดครั้งถัดไป', 'Ask at the next download'],
  downloaderPrivate: ['หน้าต่างส่วนตัวดาวน์โหลดเองเสมอ', 'Private windows always download by themselves.'],
  hand: ['ดาวน์โหลดด้วย IngUn Downloader', 'Download with IngUn Downloader'], asking: ['รอคำตอบใน IngUn Downloader', 'Waiting for IngUn Downloader'], given: ['ส่งให้ IngUn Downloader แล้ว', 'Handed to IngUn Downloader'],
  mediaFound: ['วิดีโอหรือเสียงในหน้านี้ที่ดาวน์โหลดได้', 'Videos and music on this page to download'],
  notInstalled: ['ยังไม่ได้ติดตั้งในเครื่องนี้', 'Not installed on this computer'], visit: ['ไปที่เว็บไซต์', 'Website'],
  about: ['เกี่ยวกับ', 'About'], isDefault: ['ตั้งเป็นเบราว์เซอร์หลัก', 'Make this the default browser'], openSettings: ['เปิดการตั้งค่าของระบบ', 'Open system settings'], makeDefault: ['ตั้งเป็นเบราว์เซอร์หลัก', 'Make default'], madeDefault: ['ตั้งเป็นเบราว์เซอร์หลักแล้ว', 'This is now the default browser'], notDefault: ['ตั้งไม่สำเร็จ ตั้งได้ในการตั้งค่าของระบบ', 'That did not work. You can choose it in the system settings'], version: ['เวอร์ชัน', 'Version'],
};
let thai = navigator.language.startsWith('th');
const t = key => TEXT[key][thai ? 0 : 1];

let state = null;      // what the app last sent
let hints = [];        // rows under the address bar
let picked = -1;
let typed = '';
let shown = '';        // which page is drawn, so that it is not redrawn needlessly

function el(tag, props, ...children) {
  const node = document.createElement(tag);
  for (const [key, value] of Object.entries(props || {})) {
    if (key.startsWith('on')) node.addEventListener(key.slice(2), value);
    else if (key in node && key !== 'list') node[key] = value;
    else node.setAttribute(key, value);
  }
  node.append(...children.filter(c => c != null && c !== false));
  return node;
}
function icon(name) {
  const svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
  const use = document.createElementNS('http://www.w3.org/2000/svg', 'use');
  use.setAttribute('href', '#i-' + name);
  svg.append(use);
  return svg;
}
const setIcon = (node, name) => node.querySelector('use').setAttribute('href', '#i-' + name);
const PAGES = { 'ingun:account': 'key', 'ingun:settings': 'gear', 'ingun:history': 'clock', 'ingun:bookmarks': 'star', 'ingun:downloads': 'down' };
const pageName = url => url === 'ingun:home' ? t('newTab') : PAGES[url] ? t(url.slice(6)) : url;
const label = tab => tab.title || pageName(tab.url).replace(/^https?:\/\/(www\.)?/, '');

// ---- Layout: the app places the web page under the toolbar ----
let sent = '';
function layout() {
  const top = $('chrome').offsetHeight, shift = $('suggest').offsetHeight + ($('shelf').className === 'flow' ? $('shelf').offsetHeight : 0) + ($('update').classList.contains('flow') ? $('update').offsetHeight : 0);
  const now = top + ',' + shift;
  if (now !== sent) { sent = now; post('layout', { top, shift }); }
}

// ---- Tabs ----
const nodes = new Map();
let drag = null, hover = 0;

function makeTab(id) {
  const parts = { fav: el('span', { className: 'fav' }), snd: el('button', { className: 'snd', tabIndex: -1 }, icon('sound')), name: el('span', { className: 'name' }), shut: el('button', { className: 'shut', tabIndex: -1 }, icon('x')) };
  const node = el('div', { className: 'tab', role: 'tab', tabIndex: 0 }, parts.fav, parts.name, parts.snd, parts.shut);
  parts.shut.addEventListener('click', e => { e.stopPropagation(); post('close', { id }); });
  parts.snd.addEventListener('click', e => { e.stopPropagation(); post('mute', { id }); });
  node.addEventListener('pointerdown', e => {
    if (e.button !== 0 || e.target.closest('button')) return;
    if (state.active !== id) post('select', { id });
    drag = { id, node, x: e.clientX, moved: false };
    node.setPointerCapture(e.pointerId);
  });
  node.addEventListener('pointermove', e => {
    if (!drag || drag.id !== id) return;
    const dx = e.clientX - drag.x;
    if (!drag.moved && Math.abs(dx) < 6) return;
    drag.moved = true;
    node.classList.add('drag');
    node.style.translate = dx + 'px';
  });
  const drop = () => {
    if (!drag || drag.id !== id) return;
    const { moved } = drag;
    drag = null;
    if (moved) {
      const middle = node.getBoundingClientRect().left + node.offsetWidth / 2;
      const to = [...$('tabs').children].filter(n => n !== node).filter(n => { const r = n.getBoundingClientRect(); return r.left + r.width / 2 < middle; }).length;
      post('move', { id, to });
    }
    node.classList.remove('drag');
    node.style.translate = '';
  };
  node.addEventListener('pointerup', drop);
  node.addEventListener('pointercancel', drop);
  // A sleeping tab starts to load while the pointer rests on it, before the click.
  node.addEventListener('pointerenter', () => { hover = setTimeout(() => { if (node.classList.contains('asleep')) post('warm', { id }); }, 120); });
  node.addEventListener('pointerleave', () => clearTimeout(hover));
  node.addEventListener('auxclick', e => { if (e.button === 1) { e.preventDefault(); post('close', { id }); } });
  node.addEventListener('contextmenu', e => { e.preventDefault(); post('tabMenu', { id }); });
  node.addEventListener('keydown', e => { if (e.key === 'Enter' || e.key === ' ') post('select', { id }); });
  return Object.assign(node, { parts });
}

function drawIcon(holder, tab) {
  const key = tab.loading ? 'loading' : tab.icon || PAGES[tab.url] || (tab.url === 'ingun:home' ? 'home' : 'globe');
  if (holder.dataset.key === key) return;
  holder.dataset.key = key;
  if (tab.loading) return holder.replaceChildren(el('span', { className: 'spin' }));
  if (tab.icon) return holder.replaceChildren(el('img', { src: tab.icon, alt: '', referrerPolicy: 'no-referrer', onerror: () => holder.replaceChildren(icon('globe')) }));
  if (tab.url === 'ingun:home') return holder.replaceChildren(el('img', { src: 'logo.png', alt: '' }));
  holder.replaceChildren(icon(key));
}

function drawTabs() {
  const strip = $('tabs'), alive = new Set();
  state.tabs.forEach((tab, i) => {
    alive.add(tab.id);
    let node = nodes.get(tab.id);
    if (!node) nodes.set(tab.id, node = makeTab(tab.id));
    if (strip.children[i] !== node) strip.insertBefore(node, strip.children[i] || null);
    const on = tab.id === state.active;
    node.classList.toggle('on', on);
    node.classList.toggle('pin', tab.pinned);
    node.classList.toggle('asleep', tab.asleep);
    node.setAttribute('aria-selected', on);
    node.title = label(tab) + (tab.asleep ? '\n' + t('asleep') : '');
    node.parts.name.textContent = label(tab);
    node.parts.shut.title = t('closeTab');
    node.parts.snd.hidden = !(tab.playing || tab.muted);
    node.parts.snd.title = t(tab.muted ? 'unmute' : 'mute');
    setIcon(node.parts.snd, tab.muted ? 'mute' : 'sound');
    drawIcon(node.parts.fav, tab);
  });
  for (const [id, node] of nodes) if (!alive.has(id)) { node.remove(); nodes.delete(id); }
}

// ---- Toolbar ----
function drawBar() {
  const web = !state.url.startsWith('ingun:'), tab = state.tabs.find(x => x.id === state.active);
  $('back').disabled = !state.back;
  $('fwd').disabled = !state.forward;
  $('reload').disabled = !web;
  setIcon($('reload'), tab.loading ? 'x' : 'reload');
  $('reload').title = $('reload').ariaLabel = t(tab.loading ? 'stop' : 'reload');
  const url = $('url');
  if (document.activeElement !== url || url.dataset.tab !== String(state.active)) {
    url.value = state.url === 'ingun:home' ? '' : pretty(state.url);
    if (url.dataset.tab !== String(state.active)) closeHints();
  }
  url.dataset.tab = state.active;
  url.placeholder = url.ariaLabel = t('address');
  const secure = state.url.startsWith('https:'), bad = state.url.startsWith('http:') && !/^http:\/\/(localhost|127\.|\[::1\])/.test(state.url);
  setIcon($('site'), secure ? 'lock' : bad ? 'warn' : web ? 'globe' : 'search');
  $('site').classList.toggle('bad', bad);
  $('site').title = secure ? t('secure') : bad ? t('insecure') : '';
  $('star').hidden = !web;
  $('star').classList.toggle('on', state.bookmarked);
  $('star').title = $('star').ariaLabel = t(state.bookmarked ? 'unbookmark' : 'bookmark');
  $('key').hidden = !state.login;
  $('zoom').hidden = state.zoom === 1 || !web;
  $('zoom').textContent = Math.round(state.zoom * 100) + '%';
  $('shield').hidden = !state.settings.block || !/^https?:/.test(state.url);
  $('shield').className = state.blockHere ? 'on' : 'off';
  $('shield').title = $('shield').ariaLabel = t(state.blockHere ? 'shieldOn' : 'shieldOff');
  $('print').disabled = !web;
  $('capture').disabled = !web || state.pdf || state.print;
  $('media').hidden = !state.media;
  $('media').title = $('media').ariaLabel = `${t('mediaFound')}: ${state.media}`;
  $('media').querySelector('b').textContent = state.media;
  drawRing();
  $('private').hidden = !state.private;
  const marks = $('marks');
  marks.hidden = !state.bookmarks.length;
  const key = JSON.stringify(state.bookmarks);
  if (marks.dataset.key !== key) {
    marks.dataset.key = key;
    marks.replaceChildren(...state.bookmarks.map(b => el('button', { className: 'mark', title: b.title + '\n' + b.url, onclick: e => openLink(e, b.url), onauxclick: e => openLink(e, b.url) }, icon('globe'), el('span', {}, b.title))));
  }
}
const pretty = url => { try { return decodeURI(url); } catch { return url; } };
function openLink(e, url) {
  if (e.button === 2) return;
  if (e.button === 1 || e.ctrlKey || e.metaKey) post('open', { url, background: true });
  else post('go', { text: url });
}

// ---- Address bar ----
function closeHints() {
  hints = []; picked = -1;
  $('suggest').hidden = true;
  $('url').setAttribute('aria-expanded', 'false');
  layout();
}
function drawHints(message) {
  if (message.text !== $('url').value || document.activeElement !== $('url')) return;
  hints = [{ kind: message.search ? 'search' : 'globe', url: message.text, title: message.text, first: true, search: message.search }, ...message.items];
  picked = -1;
  $('suggest').replaceChildren(...hints.map((h, i) => el('div', { className: 'hint', role: 'option', onpointerdown: e => { e.preventDefault(); openHint(i, e); } },
    icon({ bookmark: 'star', history: 'clock' }[h.kind] || h.kind),
    el('b', {}, h.title || h.url),
    el('i', {}, h.first ? t(h.search ? 'searchFor' : 'goTo') : pretty(h.url).replace(/^https?:\/\/(www\.)?/, '')))));
  $('suggest').hidden = false;
  $('url').setAttribute('aria-expanded', 'true');
  layout();
}
function openHint(i, e) {
  const url = hints[i].url;
  if (e.button === 1 || e.ctrlKey || e.metaKey) post('open', { url, background: true });
  else { $('url').blur(); closeHints(); post('go', { text: url }); }
}
$('url').addEventListener('input', () => {
  typed = $('url').value;
  if (typed.trim()) post('suggest', { text: typed }); else closeHints();
});
$('url').addEventListener('focus', () => setTimeout(() => $('url').select()));
$('url').addEventListener('blur', () => { closeHints(); if (state) drawBar(); });
$('url').addEventListener('keydown', e => {
  if (e.isComposing) return;
  if ((e.key === 'ArrowDown' || e.key === 'ArrowUp') && hints.length) {
    e.preventDefault();
    picked = e.key === 'ArrowDown' ? (picked + 1) % hints.length : (picked <= 0 ? hints.length : picked) - 1;
    [...$('suggest').children].forEach((n, i) => n.classList.toggle('on', i === picked));
    $('url').value = picked > 0 ? pretty(hints[picked].url) : typed;
  } else if (e.key === 'Escape') {
    if (hints.length) closeHints();
    $('url').value = state.url === 'ingun:home' ? '' : pretty(state.url);
    $('url').select();
  }
});
$('field').addEventListener('submit', e => {
  e.preventDefault();
  const text = picked > 0 ? hints[picked].url : $('url').value;
  if (!text.trim()) return;
  $('url').blur();
  closeHints();
  post('go', { text });
});

// ---- Find in page ----
function find(back, fresh) {
  const text = $('findtext').value;
  $('findcount').textContent = '';
  if (pdf) return findPdf(back, fresh);
  if (text) post('search', { text, back, fresh });
}
function closeFind() {
  $('findbar').hidden = true;
  layout();
  post('focusPage');
}
// ---- Questions about logins, under the toolbar ----
let asking = null;
let unasked = null;         // a question that came before the first state
function drawAsk(message) {
  if (!state) return void (unasked = message);
  asking = message.kind ? { ...message, tab: state.active } : null;
  const bar = $('ask');
  bar.hidden = !asking;
  if (!asking) { bar.replaceChildren(); layout(); return post('focusPage'); }
  const { kind, site = '', locked, device } = message, host = site.replace(/^https?:\/\//, '');
  const button = (text, run, go) => el('button', { type: 'button', className: go ? 'btn go' : 'btn', onclick: run }, text);
  const close = button(t('notNow'), () => { post('login', { do: 'skip' }); drawAsk({}); });
  if (kind === 'note') {
    bar.onsubmit = e => { e.preventDefault(); drawAsk({}); };
    bar.replaceChildren(icon(message.bad ? 'warn' : 'print'), el('span', {}, message.text), el('button', { className: 'btn' }, t('close')));
    return layout();
  }
  if (kind === 'downloader') {
    const answer = (what, text) => button(t(text), () => post('downloader', { do: what }));
    bar.onsubmit = e => e.preventDefault();
    // All answers look alike, so that none is pushed on the user.
    bar.replaceChildren(icon('down'), el('span', { className: 'why' }, t('downloaderAsk'), el('small', {}, t('downloaderShares'))), answer('always', 'handAlways'), answer('choose', 'handChoose'), answer('no', 'handNo'));
    return layout();
  }
  if (kind === 'pdfKey') {
    const input = el('input', { type: 'password', placeholder: t('password'), ariaLabel: t('password'), autocomplete: 'off' });
    const { doc, at } = message;
    bar.onsubmit = e => { e.preventDefault(); drawAsk({}); askPdf('unlock', { doc, at, password: input.value }); };
    bar.replaceChildren(...[icon('lock'), el('span', {}, `${t('pdfKey')} ${message.name}`), message.again && el('span', { className: 'bad' }, t('pdfWrong')), input, el('button', { className: 'btn go' }, t('add')), button(t('cancel'), () => { drawAsk({}); askPdf('skip', { doc }); })].filter(Boolean));
    layout();
    return input.focus();
  }
  if (kind === 'capture' || kind === 'saved') {
    const again = what => button(t(what === 'downloadOpen' ? 'open' : 'show'), () => { post(what, { id: message.id }); drawAsk({}); });
    bar.onsubmit = e => e.preventDefault();
    bar.replaceChildren(icon(message.what === 'pdf' ? 'down' : 'camera'), el('span', {}, kind === 'capture' ? t('capturing') : message.ok ? `${t('captured')} ${message.name}` : t(message.what === 'pdf' ? 'pdfFailed' : 'captureFailed')),
      ...(message.ok ? [again('downloadOpen'), again('downloadShow')] : []), el('button', { type: 'button', className: 'btn', onclick: () => drawAsk({}) }, t('close')));
    return layout();
  }
  const secret = el('input', { type: 'password', placeholder: t('master'), ariaLabel: t('master'), autocomplete: 'off' });
  const user = el('input', { value: message.user || '', placeholder: t('user'), ariaLabel: t('user'), spellcheck: false, autocomplete: 'off' });
  const send = more => post('login', { do: kind === 'save' ? 'save' : 'unlock', user: user.value, secret: secret.value, ...more });
  bar.onsubmit = e => { e.preventDefault(); if (kind !== 'logins') { send(); if (!locked && kind === 'save') drawAsk({}); } };
  const hello = device && (locked || kind === 'unlock') && button(t('hello'), () => send({ with: 'device' }));
  const go = text => el('button', { className: 'btn go' }, text);
  bar.replaceChildren(icon('key'), ...(kind === 'save' ? [el('span', {}, `${t(message.known ? 'askUpdate' : 'askSave')} ${host}`), user, locked && secret, go(t('save')), hello, !locked && button(t('never'), () => { post('login', { do: 'never' }); drawAsk({}); }), close]
    : kind === 'unlock' ? [el('span', {}, t('askUnlock')), secret, go(t('unlock')), hello, close]
      : [el('span', {}, `${t(message.logins.length ? 'askWhich' : 'askNone')} (${host})`), ...message.logins.map(l => button(l.user || host, () => post('login', { do: 'fill', entry: l.id }))), !message.logins.length && button(t('openAccount'), () => { drawAsk({}); post('open', { url: 'ingun:account' }); }), close]).filter(Boolean));
  layout();
  if (kind === 'unlock') { post('focusUi'); secret.focus(); }
}
$('ask').addEventListener('keydown', e => { if (e.key === 'Escape') { post('login', { do: 'skip' }); drawAsk({}); } });

$('findtext').addEventListener('input', () => find(false, true));
$('findtext').addEventListener('keydown', e => {
  if (e.key === 'Escape') closeFind();
  if (e.key === 'Enter' && e.shiftKey) { e.preventDefault(); find(true); }
});
$('findbar').addEventListener('submit', e => { e.preventDefault(); find(false); });
$('findprev').addEventListener('click', () => find(true));
$('findclose').addEventListener('click', closeFind);
function openFind() {
  $('findbar').hidden = false;
  layout();
  $('findtext').focus();
  $('findtext').select();
}

document.querySelectorAll('[data-c]').forEach(b => b.addEventListener('click', () => post(b.dataset.c)));
$('reload').addEventListener('click', e => post(state.tabs.find(x => x.id === state.active).loading ? 'stop' : e.shiftKey ? 'hardReload' : 'reload'));

// ---- Built-in pages ----
const section = (...children) => $('page').replaceChildren(el('section', {}, ...children));
const load = (page, text) => post('data', { page, text });

function drawPage() {
  const key = [state.active, state.url, state.problem, state.why?.why, state.pdf, state.print, thai, state.private].join('|');
  if (key === shown) return;
  shown = key;
  leavePdf();
  leavePrint();
  if (state.problem === 'crime') {
    const { why, name, site, strict } = state.why || {};
    const listed = !why || why === 'listed';
    section(el('div', { className: 'start crime' }, icon('shield'), el('h1', {}, listed ? t('crime') : t('crime_' + why) + (name ? ' ' + name : '')), el('p', { className: 'where' }, state.url), el('p', { className: 'note' }, t(listed ? 'crimeNote' : `crime_${why}_n`)),
      site && el('p', { className: 'real' }, icon('shield'), el('span', {}, t('realSite'), ' ', el('b', {}, site))),
      el('p', {}, el('button', { className: 'btn go', id: 'leaveCrime', onclick: () => post('leaveCrime') }, t('leaveCrime'))),
      strict ? el('p', { className: 'note' }, t('strictCrime')) : el('button', { className: 'pass', id: 'passCrime', onclick: () => post('passCrime') }, t(listed ? 'passCrime' : 'passOdd')),
      !listed && el('p', { className: 'by' }, t(why === 'gambling' ? 'gamblingBy' : 'scannedBy'))));
    // The address that was typed or left behind must not look like that of this page.
    $('url').value = state.url;
    $('leaveCrime').focus();
    return;
  }
  if (state.problem) {
    section(el('div', { className: 'start' }, el('h1', {}, t(state.problem)), el('p', { className: 'note' }, pretty(state.url)), el('p', { className: 'note' }, t(state.problem + 'Note')), el('p', { style: 'margin-top:22px' }, el('button', { className: 'btn go', onclick: () => post('reload') }, t('retry')))));
    return;
  }
  if (state.print) return drawPrint();
  if (state.pdf) return drawPdf();
  if (!state.url.startsWith('ingun:')) return $('page').replaceChildren();
  const page = state.url.slice(6);
  if (!['home', 'history', 'bookmarks', 'downloads', 'settings', 'account'].includes(page)) return section(el('p', { className: 'none' }, t('unknown')));
  $('page').replaceChildren();
  $('page').scrollTop = 0;
  if (page === 'home') drawHome({ sites: [], sources: [] });
  account = null;
  load(page);
}

function drawHome({ sites, sources }) {
  const input = el('input', { placeholder: t('address'), ariaLabel: t('address'), spellcheck: false, autocomplete: 'off' });
  const old = $('page').querySelector('.start input');
  if (old) input.value = old.value;
  const focused = old && document.activeElement === old;
  const node = el('section', { className: 'start' },
    el('img', { className: 'logo', src: 'logo.png', alt: '' }),
    el('h1', {}, state.private ? t('privateTitle') : 'IngUn Browser'),
    el('form', { onsubmit: e => { e.preventDefault(); if (input.value.trim()) post('go', { text: input.value }); } }, icon('search'), input),
    state.private ? el('p', { className: 'note', style: 'margin-top:26px' }, t('privateNote'))
      : el('div', { className: 'sites' }, ...sites.map(s => el('button', { title: s.url, onclick: e => openLink(e, s.url), onauxclick: e => openLink(e, s.url) }, el('span', { className: 'tile' }, s.title[0]), el('span', {}, s.title)))),
    !state.private && sources.length ? el('div', { className: 'card' }, el('p', {}, t('importStart')), ...importButtons(sources), el('button', { className: 'btn', onclick: () => post('open', { url: 'ingun:account' }) }, t('importPass'))) : null);
  $('page').replaceChildren(node);
  if (focused) input.focus();
}

const clock = s => new Date(s * 1000).toLocaleTimeString(thai ? 'th' : 'en', { hour: '2-digit', minute: '2-digit' });
function day(s) {
  const start = d => new Date(d.getFullYear(), d.getMonth(), d.getDate()).getTime();
  const days = Math.round((start(new Date()) - start(new Date(s * 1000))) / 864e5);
  return days === 0 ? t('today') : days === 1 ? t('yesterday') : new Date(s * 1000).toLocaleDateString(thai ? 'th' : 'en', { weekday: 'long', day: 'numeric', month: 'long', year: 'numeric' });
}
const act = (name, text, run) => el('button', { className: 'act', title: text, ariaLabel: text, onclick: run }, icon(name));
const link = (title, sub, url) => el('button', { className: 'open', title: url, onclick: e => openLink(e, url), onauxclick: e => openLink(e, url) }, el('b', {}, title || url), el('i', {}, sub));

function drawHistory(items) {
  let search = $('page').querySelector('.head input');
  if (!search) {
    search = el('input', { placeholder: t('searchHistory'), ariaLabel: t('searchHistory'), oninput: () => load('history', search.value) });
    section(el('div', { className: 'head' }, el('h1', {}, t('history')), search, confirmButton(t('clearHistory'), () => post('clear', { history: true }))), el('div', { id: 'list' }));
  }
  let last = '';
  const rows = [];
  for (const v of items) {
    const d = day(v.last);
    if (d !== last) rows.push(el('div', { className: 'day' }, last = d));
    rows.push(el('div', { className: 'row' }, el('time', {}, clock(v.last)), link(v.title, pretty(v.url).replace(/^https?:\/\/(www\.)?/, ''), v.url), act('x', t('remove'), () => { post('historyRemove', { url: v.url }); })));
  }
  $('list').replaceChildren(...(rows.length ? rows : [el('p', { className: 'none' }, t('noHistory'))]));
}

function drawBookmarks(items) {
  const file = el('input', { type: 'file', accept: '.html,.htm', hidden: true, onchange: async () => {
    const text = await file.files[0]?.text();
    if (!text) return;
    const found = [...new DOMParser().parseFromString(text, 'text/html').querySelectorAll('a[href]')].map(a => ({ url: a.href, title: a.textContent.trim() }));
    post('bookmarkImport', { items: found });
  } });
  section(el('div', { className: 'head' }, el('h1', {}, t('bookmarks')), file, el('button', { className: 'btn', onclick: () => file.click() }, t('import')), el('button', { className: 'btn', disabled: !items.length, onclick: () => post('bookmarkExport') }, t('export'))),
    ...(items.length ? items.map(b => {
      const row = el('div', { className: 'row' }, icon('globe'), link(b.title, pretty(b.url).replace(/^https?:\/\/(www\.)?/, ''), b.url),
        act('edit', t('rename'), () => {
          const save = () => post('bookmarkEdit', { url: b.url, title: input.value.trim() || b.title });
          const input = el('input', { value: b.title, onkeydown: e => { if (e.key === 'Enter') input.blur(); }, onblur: save });
          row.replaceChildren(input);
          input.select();
        }),
        act('x', t('remove'), () => post('bookmarkRemove', { url: b.url })));
      return row;
    }) : [el('p', { className: 'none' }, t('noBookmarks'))]));
}

function confirmButton(text, run) {
  let armed = false;
  const button = el('button', { className: 'btn', onclick: () => {
    if (!armed) { armed = true; button.textContent = t('sure'); button.classList.add('go'); return; }
    armed = false;
    button.classList.remove('go');
    button.textContent = t('cleared');
    run();
  }, onblur: () => { if (armed) { armed = false; button.classList.remove('go'); button.textContent = text; } } }, text);
  return button;
}

// ---- Import and account ----
const importButtons = sources => sources.map((s, i) => el('button', { className: 'btn', onclick: e => { e.target.disabled = true; importing = e.target; post('import', { from: i }); } }, s.name));
let importing = null;
function imported(counts) {
  if (counts.passwords !== undefined) return note(counts.passwords ? `${t('csvDone')} (${counts.passwords})` : t('format'), !counts.passwords);
  if (importing) importing.textContent = `${t('imported')} ${counts.bookmarks + counts.history}`;
}
const chooseFile = (accept, run) => {
  const input = el('input', { type: 'file', accept, onchange: async () => { if (input.files[0]) run(await input.files[0].text(), input.files[0].name); } });
  input.click();
};

let account = null, form = '', mark = '';
const ask = (what, more) => post('account', { do: what, ...more });
function note(text, bad) {
  const line = $('accountNote');
  if (line) { line.textContent = text; line.className = bad ? 'bad' : 'hintline'; line.scrollIntoView({ block: 'nearest' }); }
}
const ERRORS = { short: 'short', wrong: 'wrong', format: 'format', system: 'sysError', site: 'badSite', secret: 'badSecret' };
function accountError(name) {
  const text = t(ERRORS[name] || 'sysError');
  if (asking) {
    $('ask').querySelector('.bad')?.remove();
    $('ask').append(el('p', { className: 'bad' }, text));
    layout();
  }
  document.querySelectorAll('#page .form button').forEach(b => { b.disabled = false; });
  note(text, true);
}
/** A form with labelled fields. `run` gets their values and returns the key of an error, if any. */
function makeForm(fields, action, run, cancel) {
  const inputs = {};
  const node = el('form', { className: 'form', autocomplete: 'off', onsubmit: e => {
    e.preventDefault();
    const error = run(Object.fromEntries(Object.entries(inputs).map(([k, i]) => [k, i.value])));
    note(error ? t(error) : '', true);
  } }, ...fields.map(([key, text, small, props]) => el('label', {}, text, inputs[key] = props === AREA ? el('textarea', { spellcheck: false }) : el('input', { type: 'text', spellcheck: false, autocomplete: 'off', ...props }), small ? el('small', {}, small) : null)),
  el('div', { className: 'line' }, el('button', { className: 'btn go' }, action), cancel && el('button', { type: 'button', className: 'btn', onclick: () => openForm('') }, t('cancel'))),
  el('p', { id: 'accountNote' }));
  node.inputs = inputs;
  return node;
}
const hidden = { type: 'password' }, AREA = {};
function openForm(name) { form = name; mark = ''; drawAccount(account); }

function drawAccount(data) {
  const { state: at, name, busy, code } = data;
  if (!account || account.state !== at) form = '';
  account = data;
  // A half-filled form stays as it is when the account only reports that it is busy.
  const now = JSON.stringify([at, data.consent, form, code, thai, data.entries, data.backup, data.backupError, data.deviceOn, data.never]);
  if (now === mark && $('page').firstChild) { document.querySelectorAll('#page .form button.go').forEach(b => { b.disabled = busy; }); return; }
  mark = now;
  const title = el('h1', {}, at === 'open' ? name : t('account'));
  if (code) {
    const check = makeForm([['last', t('codeCheck'), '', { maxLength: 4 }]], t('confirm'), v => { if (v.last.toUpperCase() !== code.slice(-4)) return 'codeWrong'; ask('codeSaved'); });
    return section(el('h1', {}, t('codeTitle')), el('p', { className: 'lead' }, t('codeLead')), el('p', { className: 'code' }, code),
      el('p', { style: 'margin:12px 0 24px' }, el('button', { className: 'btn', onclick: () => { ask('copyCode'); note(t('copied')); } }, t('copy'))), check);
  }
  if (at === 'none' && !data.consent) return section(title, el('p', { className: 'lead' }, t('consentFirst')), el('button', { className: 'btn go', onclick: () => askConsent('ask') }, t('consentAllow')));
  if (at === 'none') {
    const choose = el('div', { className: 'head' }, el('button', { className: form ? 'btn' : 'btn go', onclick: () => openForm('') }, t('create')), el('button', { className: form ? 'btn go' : 'btn', onclick: () => openForm('restore') }, t('restoreAccount')));
    let file = '';
    const node = form === 'restore' ? restoreForm() : makeForm([['name', t('accountName')], ['password', t('master'), t('masterNote'), hidden], ['again', t('again'), '', hidden]], t('create'),
      v => { if (v.password !== v.again) return 'differ'; if ([...v.password].length < 10) return 'short'; ask('create', { name: v.name || 'IngUn', password: v.password }); });
    function restoreForm() {
      const picked = el('button', { type: 'button', className: 'btn', onclick: () => chooseFile('.ingun', (text, label) => { file = text; picked.textContent = label; }) }, t('choose'));
      let useCode = false;
      const node = makeForm([['secret', t('password'), '', hidden]], t('restoreAccount'), v => { if (!file) return 'format'; ask('restore', { file, secret: v.secret, with: useCode ? 'code' : '' }); });
      const swap = el('button', { type: 'button', className: 'btn', onclick: () => { useCode = !useCode; node.inputs.secret.type = useCode ? 'text' : 'password'; node.inputs.secret.placeholder = useCode ? 'XXXX-XXXX-…' : ''; swap.textContent = t(useCode ? 'usePassword' : 'useCode'); } }, t('useCode'));
      node.prepend(el('small', {}, t('restore1')), el('div', { className: 'line' }, el('span', {}, t('file')), picked));
      node.querySelector('.line:last-of-type').append(swap);
      return node;
    }
    return section(title, el('p', { className: 'lead' }, t('accountLead')), choose, node);
  }
  if (at === 'locked') {
    const useCode = form === 'code';
    const node = makeForm([['secret', t(useCode ? 'code' : 'master'), '', useCode ? { placeholder: 'XXXX-XXXX-…' } : hidden]], t('unlock'), v => { ask('unlock', { secret: v.secret, with: useCode ? 'code' : '' }); usedCode = useCode && v.secret; });
    node.querySelector('.line').append(...[data.deviceOn && data.device && el('button', { type: 'button', className: 'btn', onclick: () => ask('unlock', { with: 'device' }) }, t('hello')), el('button', { type: 'button', className: 'btn', onclick: () => openForm(useCode ? '' : 'code') }, t(useCode ? 'usePassword' : 'useCode'))].filter(Boolean));
    section(el('h1', {}, name), node);
    node.inputs.secret.focus();
    return;
  }
  drawOpenAccount(data, title);
}

let usedCode = '';
function drawOpenAccount(data, title) {
  const top = $('page').scrollTop;
  const editing = data.entries.find(e => 'edit' + e.id === form);
  if (form === 'login' || form === 'key' || editing) {
    const isKey = editing ? editing.kind === 'key' : form === 'key';
    const node = makeForm([['site', t(isKey ? 'keyName' : 'site'), '', { value: editing?.site || '', placeholder: isKey ? '' : 'github.com' }], !isKey && ['user', t('user'), '', { value: editing?.user || '' }],
      ['secret', t(isKey ? 'key' : 'password'), editing ? t('keep') : '', isKey ? AREA : hidden], ['note', t('note'), '', { value: editing?.note || '' }]].filter(Boolean), t('save'),
    v => { if (!editing && !v.secret) return 'badSecret'; ask('put', { ...v, kind: isKey ? 'key' : 'login', entry: editing?.id }); }, true);
    if (!isKey) node.querySelector('.line').append(el('button', { type: 'button', className: 'btn', onclick: () => { node.inputs.secret.type = 'text'; node.inputs.secret.value = generate(); } }, t('generate')));
    section(el('h1', {}, t(editing ? 'change' : isKey ? 'addKey' : 'addLogin')), node);
    node.inputs.site.focus();
    return;
  }
  if (form === 'password' || form === 'newCode') {
    const old = usedCode && form === 'password' ? [] : [['old', t('oldMaster'), '', hidden]];
    const node = makeForm(form === 'password' ? [...old, ['password', t('newMaster'), t('masterNote'), hidden], ['again', t('again'), '', hidden]] : old, t(form === 'password' ? 'save' : 'newCode'),
      v => { if (form === 'password' && v.password !== v.again) return 'differ'; ask(form, { old: v.old ?? usedCode, password: v.password, with: v.old === undefined ? 'code' : '' }); }, true);
    return section(el('h1', {}, t(form === 'password' ? 'changeMaster' : 'newCode')), form === 'newCode' ? el('p', { className: 'lead' }, t('newCodeNote')) : null, node);
  }
  const list = el('div', { id: 'list' });
  const draw = () => {
    const words = search.value.toLowerCase();
    const rows = data.entries.filter(e => (e.site + ' ' + e.user + ' ' + e.note).toLowerCase().includes(words)).sort((a, b) => a.site.replace(/^https?:\/\/(www\.)?/, '').localeCompare(b.site.replace(/^https?:\/\/(www\.)?/, '')));
    list.replaceChildren(...(rows.length ? rows.map(entryRow) : [el('p', { className: 'none' }, t('noEntries'))]));
  };
  const search = el('input', { placeholder: t('searchEntries'), ariaLabel: t('searchEntries'), oninput: draw });
  const row = (text, small, ...controls) => el('div', { className: 'set' }, el('div', {}, text, small ? el('small', {}, small) : null), ...controls);
  const button = (text, run) => el('button', { className: 'btn', onclick: run }, text);
  const backupButton = button(t('pickBackup'), () => ask('backup'));
  draw();
  section(el('div', { className: 'head' }, title, search, button(t('addLogin'), () => openForm('login')), button(t('addKey'), () => openForm('key')), button(t('lock'), () => ask('lock'))),
    usedCode ? el('div', { className: 'warn' }, el('span', {}, t('setPassword')), button(t('changeMaster'), () => openForm('password'))) : null,
    !data.backup || data.backupError ? el('div', { className: 'warn' }, el('span', {}, t(data.backup ? 'backupBroken' : 'noBackup')), backupButton) : null,
    el('p', { id: 'accountNote', className: 'hintline' }), list,
    el('h2', {}, t('settings')),
    data.backup && !data.backupError ? row(t('backup'), data.backup, button(t('show'), () => ask('backupShow')), backupButton) : null,
    row(t('importCsv'), t('importCsvNote'), button(t('choose'), () => chooseFile('.csv', file => ask('importPasswords', { file })))),
    data.device ? row(t('helloSet'), t('helloNote'), el('input', { type: 'checkbox', checked: data.deviceOn, onchange: e => ask('device', { on: e.target.checked }) })) : null,
    row(t('changeMaster'), '', button(t('change'), () => openForm('password'))),
    row(t('newCode'), t('newCodeNote'), button(t('newCode'), () => openForm('newCode'))),
    ...data.never.map((site, i) => row(site, i ? '' : t('neverSites'), button(t('remove'), () => ask('allow', { site })))),
    row(t('deleteAccount'), t('deleteNote'), confirmButton(t('remove'), () => ask('delete'))));
  $('page').scrollTop = top;
}
function entryRow(e) {
  const host = e.site.replace(/^https?:\/\/(www\.)?/, '');
  const text = el('button', { className: 'open', title: e.note || e.site, onclick: () => e.kind === 'login' && post('open', { url: e.site }) }, el('b', {}, host), el('i', {}, e.user || e.note));
  return el('div', { className: 'row', id: 'entry' + e.id }, icon(e.kind === 'key' ? 'key' : 'globe'), text,
    act('eye', t('reveal'), ev => { const shown = ev.currentTarget.parentNode.querySelector('code'); if (shown) shown.remove(); else ask('reveal', { entry: e.id }); }),
    act('copy', t('copy'), () => { ask('copy', { entry: e.id }); note(t('copied')); }),
    act('edit', t('change'), () => openForm('edit' + e.id)),
    act('x', t('remove'), ev => { const b = ev.currentTarget; if (b.dataset.sure) return ask('remove', { entry: e.id }); b.dataset.sure = 1; b.title = t('sure'); b.style.color = '#d6402b'; note(t('sure')); setTimeout(() => { delete b.dataset.sure; b.style.color = ''; }, 3000); }));
}
function secret(id, text) {
  const row = $('entry' + id);
  if (!row || row.querySelector('code')) return;
  row.querySelector('.open').after(el('code', {}, text));
  setTimeout(() => row.querySelector('code')?.remove(), 20000);
}
/** 20 letters and digits from the system's random source, with a sign that most sites ask for. */
function generate() {
  const letters = 'abcdefghijkmnpqrstuvwxyzABCDEFGHJKLMNPQRSTUVWXYZ23456789', out = [];
  while (out.length < 20) for (const n of crypto.getRandomValues(new Uint8Array(32))) if (n < 224 && out.length < 20) out.push(letters[n % 56]);
  for (const i of [5, 11, 17]) out[i] = '-';
  return out.join('');
}

/** The part of the settings that was pressed in the list on the left. */
let pressed = -1;
function drawSettings({ values, engines, downloadDir, version, engine, system, account: has, sources, addons }) {
  const page = $('page'), again = page.querySelector('.prefs'), top = again ? page.scrollTop : 0;
  if (!again) pressed = -1;
  const set = (key, value) => post('set', { key, value });
  const row = (title, note, control) => el('label', { className: 'set' }, el('div', {}, title, note ? el('small', {}, note) : null), control);
  const choice = (key, options) => el('select', { onchange: e => set(key, e.target.value) }, ...options.map(([value, text]) => el('option', { value, selected: values[key] === value }, text)));
  const toggle = key => el('input', { type: 'checkbox', checked: values[key], onchange: e => set(key, e.target.checked) });
  const field = (key, placeholder) => el('input', { value: values[key], placeholder, spellcheck: false, onchange: e => set(key, e.target.value.trim()) });
  // A choice of a few, each with a picture or a line of text.
  const cards = (key, title, note, options) => el('div', { className: 'pick', role: 'radiogroup', ariaLabel: title }, el('div', {}, title, note && el('small', {}, note)),
    el('div', { className: 'cards' }, ...options.map(([value, text, more, picture]) => el('label', {}, el('input', { type: 'radio', name: key, checked: values[key] === value, onchange: () => set(key, value) }),
      picture, el('b', {}, text), more && el('small', {}, more)))));
  const mini = look => el('span', { className: 'look ' + look }, el('i', {}), el('i', {}));
  const part = (name, sign, ...rows) => el('div', { className: 'part', id: 'set-' + name }, el('h2', {}, icon(sign), t(name)), el('div', { className: 'panel' }, ...rows.filter(Boolean)));
  const parts = [
    part('look', 'eye',
      cards('theme', t('theme'), '', ['system', 'light', 'dark'].map(v => [v, t(v), '', mini(v)])),
      row(t('lang'), '', choice('lang', [['auto', t('system')], ['th', 'ไทย'], ['en', 'English']])),
      row(t('bar'), t('barNote'), toggle('bookmark_bar'))),
    part('speed', 'bolt',
      cards('memory', t('memory'), t('memoryNote'), ['max', 'balanced', 'off'].map(v => [v, t(v), t(v + 'Note')])),
      row(t('readyPins'), t('readyPinsNote'), toggle('ready_pins'))),
    part('browsing', 'globe',
      row(t('engine'), '', choice('engine', engines)),
      row(t('homepage'), t('homepageNote'), field('homepage', 'example.com')),
      row(t('restore'), t('restoreNote'), toggle('restore')),
      row(t('downloadDir'), downloadDir, el('button', { className: 'btn', onclick: () => post('pickFolder') }, t('choose'))),
      row(t('askWhere'), t('askWhereNote'), toggle('ask_where')),
      system === 'windows' && row(t('askPrograms'), t('askProgramsNote'), toggle('ask_programs')),
      row(t('importFrom'), sources.length ? t('importNote') : t('importNone'), sources.length ? el('div', { className: 'many' }, ...importButtons(sources)) : null)),
    part('privacy', 'shield',
      row(t('account'), t('accountLead'), el('button', { className: 'btn', onclick: () => post('open', { url: 'ingun:account' }) }, t(has ? 'openAccount' : 'create'))),
      row(t('block'), t('blockNote'), toggle('block')),
      row(t('gambling'), t('gamblingNote'), toggle('gambling')),
      row(t('consentSetting'), t('consentSettingNote'), el('input', { id: 'consentSetting', type: 'checkbox', checked: values.consent === 'yes', onclick: e => { e.preventDefault(); askConsent(values.consent === 'yes' ? 'stop' : 'ask'); } })),
      row(t('clearAll'), t('clearNote'), confirmButton(t('clearNow'), () => post('clear', { history: true, downloads: true, site: true })))),
    part('apps', 'pack', ...addons.map(([id, ready]) => id === 'downloader' && ready ? row('IngUn Downloader', `${t('downloaderNote')} · ${t('downloaderShares')} ${t('downloaderPrivate')}`,
      el('select', { id: 'downloaderSetting', onchange: e => post('downloader', { do: e.target.value }) }, ...[['', 'handUnset'], ['always', 'handAlways'], ['choose', 'handChoose'], ['no', 'handNo']].filter(([v]) => v || !values.downloader)
        .map(([value, text]) => el('option', { value, selected: values.downloader === value }, t(text))))) : row('IngUn ' + id[0].toUpperCase() + id.slice(1), ready ? t(id + 'Note') : `${t(id + 'Note')} · ${t('notInstalled')}`,
      ready ? el('input', { type: 'checkbox', checked: !values.addons_off.includes(id), onchange: e => set('addons_off', e.target.checked ? values.addons_off.filter(o => o !== id) : [...values.addons_off, id]) })
        : el('button', { className: 'btn', onclick: () => post('open', { url: `https://ingun-${id}.vercel.app/` }) }, t('visit'))))),
    part('about', 'info',
      el('div', { className: 'app' }, el('img', { src: 'logo.png', alt: '' }), el('div', {}, el('b', {}, 'IngUn Browser'), el('span', {}, t('tagline')),
        el('small', {}, `${t('version')} ${version} · ${{ windows: 'WebView2', macos: 'WebKit' }[system] || 'WebKitGTK'} ${engine}`))),
      row(t('updates'), t('updatesNote'), el('button', { id: 'checkUpdate', className: 'btn', onclick: e => { e.currentTarget.disabled = true; $('checked').textContent = t('checkingUpdate'); post('update', { do: 'check' }); } }, t('checkUpdate')), el('span', { id: 'checked', role: 'status' })),
      row(t('isDefault'), t('defaultNote'), el('button', { className: 'btn', onclick: () => post('defaultBrowser') }, t(system === 'linux' ? 'makeDefault' : 'openSettings')), el('span', { id: 'madeDefault', role: 'status' }))),
  ];
  const links = [['look', 'eye'], ['speed', 'bolt'], ['browsing', 'globe'], ['privacy', 'shield'], ['apps', 'pack'], ['about', 'info']].map(([name, sign], i) =>
    el('button', { onclick: () => { pressed = i; $('set-' + name).scrollIntoView({ behavior: matchMedia('(prefers-reduced-motion: reduce)').matches ? 'auto' : 'smooth' }); page.onscroll(); } }, icon(sign), t(name)));
  page.replaceChildren(el('section', { className: 'prefs' }, el('nav', {}, el('h1', {}, t('settings')), ...links), el('div', {}, ...parts)));
  // The list on the left follows the page.
  page.onscroll = () => {
    if (!parts[0].isConnected) return void (page.onscroll = null);
    const end = page.scrollTop + page.clientHeight >= page.scrollHeight - 4;
    const first = Math.max(0, parts.filter(p => p.getBoundingClientRect().top - page.getBoundingClientRect().top < 120).length - 1);
    // In a large window the last parts cannot reach the top, so the one that was pressed counts there.
    const now = !end ? first : pressed >= first ? pressed : page.scrollTop ? parts.length - 1 : first;
    links.forEach((link, i) => link.classList.toggle('on', i === now));
  };
  page.scrollTop = top;
  page.onscroll();
}

const DRAW = { home: drawHome, history: drawHistory, bookmarks: drawBookmarks, downloads: items => drawDownloads(items), settings: drawSettings, account: drawAccount };

// ---- Messages from the app ----
function receive(message) {
  switch (message.type) {
    case 'state': {
      state = message;
      if (thai !== state.settings.thai || !document.documentElement.lang) translate(state.settings.thai);
      document.documentElement.classList.toggle('private', state.private);
      applyTheme();
      // A question about filling in belongs to the tab it was asked in.
      if (asking && asking.tab !== state.active && !['save', 'downloader'].includes(asking.kind)) drawAsk({});
      if (shelf && shelf !== state.active) closeShelf();
      drawTabs(); drawBar(); drawPage(); layout(); drawUpdate(); drawConsent();
      if (unasked) { const message = unasked; unasked = null; drawAsk(message); }
      break;
    }
    case 'data':
      if (state && state.url === 'ingun:' + message.page) DRAW[message.page](message.items);
      break;
    case 'shelf': drawShelf(message.items); break;
    case 'started': showStarted(); break;
    case 'update': showUpdate(message); break;
    case 'updateProgress': drawUpdateProgress(message.percent); break;
    case 'consentFailed': consentFailed(); break;
    case 'madeDefault': if ($('madeDefault')) $('madeDefault').textContent = t(message.ok ? 'madeDefault' : 'notDefault'); break;
    case 'updateChecked': updateChecked(message.result); break;
    case 'progress': drawProgress(message.items); break;
    case 'ask': drawAsk(message); break;
    case 'answered': if (asking?.kind === 'downloader') drawAsk({}); break;
    case 'accountError': accountError(message.error); break;
    case 'accountDone': if (message.slot === 'password') usedCode = ''; form = ''; mark = ''; load('account'); break;
    case 'secret': secret(message.entry, message.secret); break;
    case 'imported': imported(message.counts); break;
    case 'pdf': if (state.pdf && !state.print) ({ open: pdfOpened, pages: pdfPages, locked: pdfKey, text: pdfText, find: pdfFound })[message.kind](message.answer); break;
    case 'print': printAnswer(message.kind, message.answer); break;
    case 'unsaved': askUnsaved(message); break;
    case 'pdfZoom': zoomPdf(message.step); break;
    case 'suggest': drawHints(message); break;
    case 'focusUrl': $('url').focus(); $('url').select(); break;
    case 'find': openFind(); break;
    case 'edit': edit(message.do, message.text); break;
    case 'findNext': $('findbar').hidden ? openFind() : find(false); break;
    case 'findPrev': $('findbar').hidden ? openFind() : find(true); break;
  }
}
function translate(toThai) {
  thai = toThai;
  document.documentElement.lang = thai ? 'th' : 'en';
  document.querySelectorAll('[data-i]').forEach(n => { n.title = n.ariaLabel = t(n.dataset.i); });
  document.querySelectorAll('[data-t]').forEach(n => { n.textContent = t(n.dataset.t); });
  document.querySelectorAll('[data-p]').forEach(n => { n.placeholder = n.ariaLabel = t(n.dataset.p); });
}
const prefersDark = matchMedia('(prefers-color-scheme: dark)');
function applyTheme() {
  const theme = state ? state.settings.theme : 'system';
  document.documentElement.classList.toggle('dark', theme === 'dark' || (theme === 'system' && prefersDark.matches));
}
prefersDark.addEventListener('change', applyTheme);
// ---- Right-click menu of text fields. The app shows it, because it can read the clipboard. ----
let edited = null;
addEventListener('contextmenu', e => {
  e.preventDefault();
  const field = e.target.closest('input:not([type=checkbox]):not([type=file]),textarea');
  if (!field) return;
  edited = field;
  field.focus();
  // Focusing the address selects all of it a moment later.
  setTimeout(() => post('editMenu', { selected: field.selectionStart !== field.selectionEnd && field.type !== 'password', empty: !field.value, address: field === $('url') || !!field.closest('.start') }), 10);
});
function edit(what, text) {
  if (!edited || !edited.isConnected) return;
  edited.focus();
  const chosen = edited.value.slice(edited.selectionStart, edited.selectionEnd);
  switch (what) {
    case 'cut': case 'copy': if (chosen) post('copy', { text: chosen }); if (what === 'cut') document.execCommand('delete'); break;
    case 'delete': document.execCommand('delete'); break;
    case 'undo': document.execCommand('undo'); break;
    case 'selectAll': edited.select(); break;
    case 'paste': document.execCommand('insertText', false, text.replace(/\s*[\r\n]+\s*/g, ' ')); break;
    case 'pasteGo': if (text.trim()) { edited.blur(); closeHints(); post('go', { text: text.trim().replace(/\s*[\r\n]+\s*/g, ' ') }); } break;
  }
}
addEventListener('dragover', e => e.preventDefault());
addEventListener('drop', e => {
  e.preventDefault();
  const url = e.dataTransfer.getData('text/uri-list').split('\n').find(l => /^https?:/.test(l));
  if (url) post('open', { url: url.trim() });
});
