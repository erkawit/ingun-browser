// The words of the user guide. [[Ctrl+F]] draws a key (Mac keys are worked out), {{Copy}} a button in the app.
// data-p limits a part to some devices. data-if="closed" shows a part until the download opens (release.js),
// data-if="open" from then on, data-if="noandroid" while there is no Android file.
// Write only about features that are in the published version.
{
const G = (id, th, en) => ({ id, th, en });
const K = (th, en, ...k) => ({ th, en, k }), Q = (...a) => ({ ...K(...a), quiz: true });
const desktop = [
  [15, 3.500, "แท็บ", "Tabs", "เว็บที่เปิดอยู่ ลากเพื่อสลับที่ได้", "The pages you have open. Drag them to reorder"],
  [34, 3.500, "แท็บที่พักอยู่", "Sleeping tab", "ชื่อเป็นตัวเอียง คลิกแล้วตื่น", "Its name is in italics. A click wakes it"],
  [69.500, 3.500, "แท็บใหม่", "New tab", "กด [[Ctrl+T]] ก็ได้", "[[Ctrl+T]] does the same"],
  [8, 9.500, "ย้อน ไปหน้า โหลดใหม่ หน้าแรก", "Back, forward, reload, home", "ปุ่มเดินทางพื้นฐาน", "The basic ways to get around"],
  [45, 9.500, "ช่องที่อยู่", "Address bar", "พิมพ์ที่อยู่เว็บหรือคำค้นในช่องเดียวกัน", "Type an address or search words in one place"],
  [80.300, 9.500, "ดาว", "Star", "เก็บหน้านี้เป็นบุ๊กมาร์ก", "Bookmarks this page"],
  [83.700, 16, "โล่", "Shield", "เปิดหรือปิดการบล็อกโฆษณาในเว็บนี้", "Turns ad blocking on or off for this site"],
  [88.200, 9.500, "พิมพ์และ Capture", "Print and capture", "พิมพ์หน้านี้ หรือเก็บเป็นภาพและ PDF", "Prints the page, or keeps it as a picture or PDF"],
  [93.300, 16, "ดาวน์โหลด", "Downloads", "วงแหวนบอกว่าไฟล์โหลดไปถึงไหนแล้ว", "The ring shows how far your files have got"],
  [97, 9.500, "เมนู", "Menu", "ทุกอย่างที่เหลืออยู่ในนี้", "Everything else is in here"]];
window.MANUAL = {
GROUPS: [G("start", "เริ่มต้น", "Getting started"), G("daily", "ใช้ทุกวัน", "Every day"), G("keep", "เก็บหน้าเว็บและ PDF", "Saving pages and PDF"), G("safe", "ความปลอดภัย", "Privacy and passwords"), G("help", "ปรับแต่งและช่วยเหลือ", "Settings and help")],

// [left %, top %, Thai name, English name, Thai text, English text]
TOUR: { windows: desktop, mac: desktop, linux: desktop, android: [
  [6.500, 13.500, "หน้าแรก", "Home", "กลับไปหน้าแรก", "Goes to your home page"],
  [17.500, 13.500, "แม่กุญแจ", "Padlock", "แตะเพื่อดูว่าการเชื่อมต่อเข้ารหัสหรือไม่", "Tap to see whether the connection is encrypted"],
  [40, 7.700, "ช่องที่อยู่", "Address bar", "พิมพ์ที่อยู่เว็บหรือคำค้น", "Type an address or search words"],
  [60.300, 13.500, "กุญแจ", "Key", "กรอกรหัสผ่านที่บันทึกไว้ เห็นเมื่อหน้านั้นมีช่องเข้าสู่ระบบ", "Fills in a saved password. Shows on pages with a sign-in form"],
  [71.500, 13.500, "โหลดใหม่", "Reload", "โหลดหน้านี้อีกครั้ง ระหว่างโหลดจะเป็นปุ่มหยุด", "Loads the page again. While it loads, this button stops it"],
  [83, 7.700, "จำนวนแท็บ", "Tab count", "แตะเพื่อดูทุกแท็บ แตะค้างเพื่อเปิดแท็บใหม่", "Tap to see all tabs, or hold to open a new one"],
  [94.500, 13.500, "เมนู", "Menu", "ทุกอย่างที่เหลืออยู่ในนี้", "Everything else is in here"]] },

KEYS: [
  { th: "แท็บและหน้าต่าง", en: "Tabs and windows", rows: [Q("เปิดแท็บใหม่", "open a new tab", "Ctrl+T"), Q("ปิดแท็บ", "close the tab", "Ctrl+W"), Q("เปิดแท็บที่เพิ่งปิดกลับมา", "reopen a tab you closed", "Ctrl+Shift+T"), K("แท็บถัดไป และก่อนหน้า", "Next and previous tab", "Ctrl+Tab", "Ctrl+Shift+Tab"), K("ไปแท็บที่ 1 ถึง 9", "Go to tab 1 to 9", "Ctrl+1", "Ctrl+9"), K("หน้าต่างใหม่", "New window", "Ctrl+N"), Q("เปิดหน้าต่างส่วนตัว", "open a private window", "Ctrl+Shift+P"), K("ปิดหน้าต่าง", "Close the window", "Ctrl+Shift+W"), K("ออกจากโปรแกรม", "Quit", "Ctrl+Shift+Q")] },
  { th: "เปิดเว็บ", en: "Getting around", rows: [Q("ไปที่ช่องที่อยู่", "go to the address bar", "Ctrl+L"), K("ย้อนกลับ และไปข้างหน้า", "Back and forward", "Alt+←", "Alt+→"), Q("โหลดหน้าใหม่", "reload the page", "Ctrl+R"), K("โหลดใหม่ทั้งหมด", "Reload everything", "Ctrl+Shift+R"), K("หน้าแรก", "Home page", "Alt+Home")] },
  { th: "ในหน้าเว็บ", en: "On a page", rows: [Q("ค้นหาในหน้า", "find words on the page", "Ctrl+F"), K("คำถัดไป และก่อนหน้า", "Next and previous match", "Ctrl+G", "Ctrl+Shift+G"), K("ขยาย ย่อ ขนาดปกติ", "Bigger, smaller, normal size", "Ctrl++", "Ctrl+-", "Ctrl+0"), K("เต็มจอ", "Full screen", "F11"), Q("พิมพ์", "print", "Ctrl+P"), Q("Capture หน้าเว็บ", "capture the page", "Ctrl+Shift+S"), K("เครื่องมือนักพัฒนา", "Developer tools", "F12")] },
  { th: "ที่เก็บไว้", en: "Things you kept", rows: [Q("เก็บหน้านี้เป็นบุ๊กมาร์ก", "bookmark this page", "Ctrl+D"), K("ซ่อนหรือแสดงแถบบุ๊กมาร์ก", "Hide or show the bookmarks bar", "Ctrl+Shift+B"), K("จัดการบุ๊กมาร์ก", "Manage bookmarks", "Ctrl+Shift+O"), Q("เปิดประวัติ", "open the history", "Ctrl+H"), Q("เปิดหน้าดาวน์โหลด", "open the downloads page", "Ctrl+J")] }
],

PAGES: [
{ id: "start", g: "start", mood: "happy",
th: { t: "หน้าแรก", h: "สวัสดี มาท่องเว็บกับน้อง IngUn กัน", s: "อ่านทีละบทสั้นๆ แล้วลองเล่นในหน้านี้ได้เลย ไม่กระทบเบราว์เซอร์จริงของคุณ", b: `
<p>เลือกอุปกรณ์ของคุณไว้ก่อน ขั้นตอน ภาพ และปุ่มลัดทุกบทจะเปลี่ยนตามให้</p>
<h2>อยากทำอะไร</h2><div data-cards="install import tabs capture pdf account"></div>
<h2>สามอย่างแรกที่ควรลอง</h2>
<ol class="steps" data-p="windows mac linux"><li>กด [[Ctrl+L]] แล้วพิมพ์ชื่อเว็บหรือสิ่งที่อยากรู้</li><li>กดรูปดาวเพื่อเก็บหน้าที่ชอบ</li><li>ปิดแท็บแล้วกด [[Ctrl+Shift+T]] แท็บจะกลับมา</li></ol>
<ol class="steps" data-p="android"><li>แตะช่องที่อยู่ แล้วพิมพ์ชื่อเว็บหรือสิ่งที่อยากรู้</li><li>แตะ ⋮ แล้วเลือก {{บันทึกบุ๊กมาร์ก}} เพื่อเก็บหน้าที่ชอบ</li><li>แตะตัวเลขจำนวนแท็บ เพื่อดูทุกหน้าที่เปิดอยู่</li></ol>
<div class="tip"><b>น้อง IngUn กระซิบ</b>อ่านถึงท้ายบทแล้วจะได้เครื่องหมายถูกในสารบัญ ลองเก็บให้ครบทุกบทนะ</div>` },
en: { t: "Welcome", h: "Hello! Let’s explore the web together", s: "Short pages you can read one at a time, with things to try right here. Your real browser is never touched.", b: `
<p>Choose your device first. The steps, pictures and shortcuts on every page follow it.</p>
<h2>What would you like to do?</h2><div data-cards="install import tabs capture pdf account"></div>
<h2>Three things to try first</h2>
<ol class="steps" data-p="windows mac linux"><li>Press [[Ctrl+L]] and type a site or something you want to know.</li><li>Click the star to keep a page you like.</li><li>Close a tab, then press [[Ctrl+Shift+T]]. It comes back.</li></ol>
<ol class="steps" data-p="android"><li>Tap the address bar and type a site or something you want to know.</li><li>Tap ⋮ and choose {{Add bookmark}} to keep a page you like.</li><li>Tap the tab count to see every page you have open.</li></ol>
<div class="tip"><b>A tip from the IngUn cat</b>Reach the end of a page and it gets a tick in the contents. Can you collect them all?</div>` } },

{ id: "install", g: "start", mood: "open",
th: { t: "ติดตั้งแอพ", s: "ใช้ฟรี ไม่ต้องสมัครสมาชิก", b: `
<div class="warn" data-if="closed" data-p="windows mac linux"><b>ยังไม่เปิดให้ดาวน์โหลด</b>รุ่นแรกกำลังจะมา ปุ่มจะเปิดที่<a href="/#download">หน้าดาวน์โหลด</a> ระหว่างนี้อ่านคู่มือไว้ก่อนได้เลย</div>
<div class="warn" data-if="noandroid" data-p="android"><b>รุ่น Android จะตามมาทีหลัง</b>รุ่นแรกเปิดให้ใช้บน Windows และ Mac ก่อน คู่มือส่วนนี้เขียนจากแอพ Android ที่กำลังทดสอบอยู่</div>
<div class="warn" data-if="nolinux" data-p="linux"><b>รุ่น Linux กำลังจะมา</b>ปุ่มจะเปิดที่<a href="/#download">หน้าดาวน์โหลด</a>เมื่อออกรุ่นถัดไป</div>
<h2>ดาวน์โหลดและติดตั้ง</h2>
<div data-p="windows"><ol class="steps"><li>ไปที่<a href="/#download">หน้าดาวน์โหลด</a> แล้วเลือกไฟล์ของ Windows</li><li>เปิดไฟล์ที่ได้ ถ้ามีหน้าต่างสีน้ำเงิน Windows protected your PC ให้กด {{More info}} ตรวจว่าชื่อไฟล์คือ <code>IngUn-Browser-Setup-x64.exe</code> แล้วกด {{Run anyway}}</li><li>กด {{ติดตั้ง}} แล้วรอสักครู่ เสร็จแล้วกด {{เปิด IngUn Browser}}</li></ol><p>อยากเปลี่ยนโฟลเดอร์ วางทางลัดบนเดสก์ท็อป หรือติดตั้งให้ทุกคนที่ใช้เครื่องนี้ ให้กด {{ตัวเลือก}} ก่อน</p><figure class="pic" data-shot="install-windows" data-alt="หน้าต่างติดตั้งบน Windows"></figure><p>ต้องใช้ Windows 10 หรือ 11 แบบ 64 บิต ถ้าไม่อยากติดตั้ง ใช้ไฟล์ <code>IngUn-Browser-Portable-x64.exe</code> เปิดใช้ได้ทันที</p></div>
<div data-p="mac"><ol class="steps"><li>ไปที่<a href="/#download">หน้าดาวน์โหลด</a> แล้วเลือกไฟล์ของ Mac</li><li>เปิดไฟล์ .dmg แล้วเปิดตัวติดตั้งข้างใน เมื่อ Mac แจ้งว่าเปิดไม่ได้ ให้กด {{Done}}</li><li>เปิด {{System Settings}} เลือก {{Privacy &amp; Security}} เลื่อนลงไปที่ Security กด {{Open Anyway}} แล้วใส่รหัสผ่านของเครื่อง</li><li>กด {{ติดตั้ง}} เสร็จแล้วกด {{เปิด IngUn Browser}}</li></ol><figure class="pic" data-shot="install-mac" data-alt="หน้าต่างติดตั้งบน Mac"></figure><p>ต้องใช้ macOS 12 ขึ้นไป ใช้ได้ทั้งชิป Apple และ Intel</p></div>
<div data-p="linux"><ol class="steps"><li>ไปที่<a href="/#download">หน้าดาวน์โหลด</a> แล้วเลือกไฟล์ให้ตรงกับระบบ: <code>.deb</code> สำหรับ Ubuntu, Debian และ Linux Mint, <code>.rpm</code> สำหรับ Fedora และ openSUSE</li><li>ดับเบิลคลิกไฟล์เพื่อติดตั้งด้วยแอพของระบบ หรือเปิดเทอร์มินัลในโฟลเดอร์ที่เก็บไฟล์ แล้วสั่ง <code>sudo apt install ./IngUn-Browser-Linux-x64.deb</code> บน Fedora ใช้ <code>sudo dnf install ./IngUn-Browser-Linux-x64.rpm</code></li><li>เปิด IngUn Browser จากเมนูแอพ</li></ol><p>บน Arch และระบบอื่น ให้ติดตั้ง WebKitGTK 4.1 ของระบบก่อน แล้วแตกไฟล์ <code>.tar.gz</code> และสั่ง <code>./install.sh</code> ในโฟลเดอร์นั้น ไม่ต้องใช้รหัสผ่าน</p><p>ต้องใช้ Ubuntu 22.04, Debian 12 หรือระบบที่ใหม่กว่า ถ้าเป็นเครื่อง ARM ให้เลือกไฟล์ที่ลงท้ายด้วย <code>arm64</code></p></div>
<div data-p="android"><ol class="steps"><li>เปิด<a href="/#download">หน้าดาวน์โหลด</a>บนมือถือ แล้วแตะไฟล์ของ Android</li><li>แตะไฟล์ที่โหลดเสร็จ ถ้าเครื่องถาม ให้อนุญาตเบราว์เซอร์ติดตั้งแอพ ติดตั้งเสร็จแล้วปิดสิทธิ์นี้ได้</li><li>เปิด IngUn Browser จากหน้าจอหลัก</li></ol><p>ต้องใช้ Android 8 ขึ้นไป</p></div>
<div data-p="windows mac"><h2>ทำไมเครื่องถึงเตือน</h2><p>คำเตือนขึ้นเพราะตัวติดตั้งยังไม่มีใบรับรองผู้เผยแพร่จาก Microsoft หรือ Apple ให้เปิดเฉพาะไฟล์ที่ดาวน์โหลดจากเว็บนี้</p></div>
<h2>ตั้งเป็นเบราว์เซอร์หลัก</h2><p>ลิงก์จากแอพอื่น เช่น อีเมลหรือแชท จะมาเปิดใน IngUn</p>
<ol class="steps"><li>เปิด <span data-p="windows mac linux">เมนู ☰</span><span data-p="android">เมนู ⋮</span> แล้วเลือก {{การตั้งค่า}}</li><li data-p="windows mac">ในหัวข้อ {{เกี่ยวกับ}} หา {{ตั้งเป็นเบราว์เซอร์หลัก}} แล้วกด {{เปิดการตั้งค่าของระบบ}}</li><li data-p="android">แตะ {{ตั้งเป็นเบราว์เซอร์หลัก}}</li><li data-p="linux">ในหัวข้อ {{เกี่ยวกับ}} กด {{ตั้งเป็นเบราว์เซอร์หลัก}}</li><li data-p="windows mac android">เลือก IngUn Browser ในหน้าจอของระบบ</li></ol>` },
en: { t: "Install the app", s: "Free, with no sign-up", b: `
<div class="warn" data-if="closed" data-p="windows mac linux"><b>Downloads are not open yet</b>The first version is on its way. The buttons will open on the <a href="/#download">download page</a>. You can read the guide in the meantime.</div>
<div class="warn" data-if="noandroid" data-p="android"><b>Android comes later</b>The first version is for Windows and Mac. This part of the guide is written from the Android app that is still being tested.</div>
<div class="warn" data-if="nolinux" data-p="linux"><b>Linux is coming</b>The buttons will open on the <a href="/#download">download page</a> with the next release.</div>
<h2>Download and install</h2>
<div data-p="windows"><ol class="steps"><li>Go to the <a href="/#download">download page</a> and choose the Windows file.</li><li>Open the file. If a blue “Windows protected your PC” window appears, click {{More info}}, check that the file is called <code>IngUn-Browser-Setup-x64.exe</code>, then click {{Run anyway}}.</li><li>Click {{Install}} and wait a moment. When it is done, click {{Open IngUn Browser}}.</li></ol><p>To change the folder, add a desktop shortcut or install for everyone on this computer, click {{Options}} first.</p><figure class="pic" data-shot="install-windows" data-alt="The installer on Windows"></figure><p>You need 64-bit Windows 10 or 11. If you would rather not install anything, <code>IngUn-Browser-Portable-x64.exe</code> runs straight away.</p></div>
<div data-p="mac"><ol class="steps"><li>Go to the <a href="/#download">download page</a> and choose the Mac file.</li><li>Open the .dmg file, then the installer inside it. When the Mac says it cannot be opened, click {{Done}}.</li><li>Open {{System Settings}}, choose {{Privacy &amp; Security}}, scroll down to Security, click {{Open Anyway}} and enter your Mac’s password.</li><li>Click {{Install}}. When it is done, click {{Open IngUn Browser}}.</li></ol><figure class="pic" data-shot="install-mac" data-alt="The installer on a Mac"></figure><p>You need macOS 12 or later, on Apple silicon or Intel.</p></div>
<div data-p="linux"><ol class="steps"><li>Go to the <a href="/#download">download page</a> and choose the file for your system: <code>.deb</code> for Ubuntu, Debian and Linux Mint, <code>.rpm</code> for Fedora and openSUSE.</li><li>Double-click the file to install it with your system’s app. Or open a terminal in its folder and run <code>sudo apt install ./IngUn-Browser-Linux-x64.deb</code>, or on Fedora <code>sudo dnf install ./IngUn-Browser-Linux-x64.rpm</code>.</li><li>Open IngUn Browser from the app menu.</li></ol><p>On Arch and other systems, install your system’s WebKitGTK 4.1 first. Then unpack the <code>.tar.gz</code> file and run <code>./install.sh</code> in its folder. It needs no password.</p><p>You need Ubuntu 22.04, Debian 12 or something newer. On an ARM computer, choose the files that end in <code>arm64</code>.</p></div>
<div data-p="android"><ol class="steps"><li>Open the <a href="/#download">download page</a> on your phone and tap the Android file.</li><li>Tap the finished download. If the phone asks, allow your browser to install apps. You can take that permission back afterwards.</li><li>Open IngUn Browser from the home screen.</li></ol><p>You need Android 8 or later.</p></div>
<div data-p="windows mac"><h2>Why does my computer warn me?</h2><p>The installer has no publisher certificate from Microsoft or Apple yet. Only open files you downloaded from this site.</p></div>
<h2>Make it your default browser</h2><p>Links from other apps, such as email or chat, will open in IngUn.</p>
<ol class="steps"><li>Open the <span data-p="windows mac linux">☰ menu</span><span data-p="android">⋮ menu</span> and choose {{Settings}}.</li><li data-p="windows mac">Under {{About}}, find {{Make this the default browser}} and click {{Open system settings}}.</li><li data-p="android">Tap {{Make this the default browser}}.</li><li data-p="linux">Under {{About}}, click {{Make default}}.</li><li data-p="windows mac android">Choose IngUn Browser on the system’s screen.</li></ol>` } },

{ id: "tour", g: "start", mood: "look",
th: { t: "รู้จักหน้าจอ", s: "ปุ่มไหนทำอะไร ดูจบในหนึ่งนาที", b: `
<h2>ส่วนต่างๆ ของหน้าต่าง</h2><div data-demo="tour"></div>
<p data-p="windows mac linux">วางเมาส์ค้างบนปุ่มไหนก็ได้ ชื่อของปุ่มจะขึ้นมาบอก</p>
<h2>เมนู</h2><p data-p="windows mac linux">เมนู ☰ ขวาสุดมีหน้าต่างใหม่ บุ๊กมาร์ก ประวัติ บัญชีและรหัสผ่าน ขยายหน้า ค้นหาในหน้า และการตั้งค่า<span data-p="mac"> บน Mac คำสั่งเดียวกันอยู่ในแถบเมนูด้านบนของจอด้วย</span></p><p data-p="android">เมนู ⋮ ขวาบนมีแท็บใหม่ บุ๊กมาร์ก ประวัติ ดาวน์โหลด ค้นหาในหน้า แชร์ พิมพ์ และการตั้งค่า บางรายการจะเห็นเฉพาะตอนเปิดเว็บอยู่</p>
<h2>หน้าเริ่มต้น</h2><p>แท็บใหม่จะเปิดหน้าเริ่มต้น มีเว็บที่คุณเข้าบ่อยให้<span data-p="windows mac linux">คลิก</span><span data-p="android">แตะ</span>ได้เลย<span data-p="windows mac linux"> พร้อมช่องค้นหา</span></p>` },
en: { t: "Tour of the screen", s: "What each button does, in one minute", b: `
<h2>Parts of the window</h2><div data-demo="tour"></div>
<p data-p="windows mac linux">Rest the mouse on any button to see its name.</p>
<h2>The menu</h2><p data-p="windows mac linux">The ☰ menu on the far right has new windows, bookmarks, history, your account and passwords, zoom, find in page and settings.<span data-p="mac"> On a Mac the same commands are also in the menu bar at the top of the screen.</span></p><p data-p="android">The ⋮ menu at the top right has new tabs, bookmarks, history, downloads, find in page, share, print and settings. Some items show only while a site is open.</p>
<h2>The start page</h2><p>A new tab opens the start page, with the sites you visit most ready to <span data-p="windows mac linux">click, and a search box</span><span data-p="android">tap</span>.</p>` } },

{ id: "import", g: "start", mood: "wink",
th: { t: "ย้ายมาจากเบราว์เซอร์เดิม", s: "ยกบุ๊กมาร์ก ประวัติ และรหัสผ่านมาด้วย", b: `
<div data-p="windows mac linux"><h2>บุ๊กมาร์กและประวัติ</h2><ol class="steps"><li>เปิดเมนู ☰ แล้วเลือก {{การตั้งค่า}}</li><li>ในหัวข้อ {{การใช้งาน}} หา {{นำเข้าจากเบราว์เซอร์อื่น}}</li><li>กดชื่อเบราว์เซอร์เดิมของคุณ รอจนปุ่มขึ้นว่า {{นำเข้าแล้ว}}</li></ol><figure class="pic" data-shot="import" data-alt="ปุ่มนำเข้าในหน้าการตั้งค่า"></figure><p>รองรับ Chrome, Edge, Brave, Vivaldi, Opera และ Firefox แอพจะแสดงเฉพาะตัวที่มีในเครื่อง</p>
<h2>จากไฟล์บุ๊กมาร์ก</h2><p>ถ้าย้ายมาจากอีกเครื่อง ให้ส่งออกบุ๊กมาร์กเป็นไฟล์ HTML ก่อน แล้วเปิดหน้า {{บุ๊กมาร์ก}} ด้วย [[Ctrl+Shift+O]] และกด {{นำเข้า}}</p></div>
<div data-p="android"><h2>บุ๊กมาร์ก</h2><ol class="steps"><li>ในเบราว์เซอร์เดิม ส่งออกบุ๊กมาร์กเป็นไฟล์ HTML</li><li>ใน IngUn แตะ ⋮ เลือก {{การตั้งค่า}} แล้วแตะ {{นำเข้าข้อมูล}}</li><li>เลือกไฟล์นั้น บุ๊กมาร์กที่มีอยู่แล้วจะไม่ซ้ำ</li></ol></div>
<h2>รหัสผ่าน</h2><p>เบราว์เซอร์อื่นไม่ยอมให้แอพอ่านรหัสผ่านตรงๆ จึงต้องส่งออกเป็นไฟล์ CSV ก่อน และต้องมี<a href="#account">บัญชีในเครื่อง</a>ที่ปลดล็อกอยู่</p>
<ol class="steps"><li>ส่งออกรหัสผ่านจากเบราว์เซอร์เดิม<span data-p="windows mac linux"> Chrome อยู่ที่ <code>chrome://password-manager/settings</code> Edge อยู่ที่ <code>edge://wallet/passwords</code> และ Firefox อยู่ที่ <code>about:logins</code></span></li><li data-p="windows mac linux">ใน IngUn เปิดเมนู ☰ เลือก {{บัญชีและรหัสผ่าน}} แล้วหา {{นำเข้ารหัสผ่านจากไฟล์ CSV}}</li><li data-p="android">ใน IngUn แตะ ⋮ เลือก {{การตั้งค่า}} แล้วแตะ {{นำเข้าข้อมูล}}</li><li>เลือกไฟล์ CSV เสร็จแล้วลบไฟล์นั้นทิ้งทันที</li></ol>
<div class="warn"><b>อย่าลืมลบไฟล์ CSV</b>ไฟล์นี้ไม่ได้เข้ารหัส ใครเปิดก็อ่านรหัสผ่านของคุณได้</div>` },
en: { t: "Move from another browser", s: "Bring your bookmarks, history and passwords", b: `
<div data-p="windows mac linux"><h2>Bookmarks and history</h2><ol class="steps"><li>Open the ☰ menu and choose {{Settings}}.</li><li>Under {{Browsing}}, find {{Import from another browser}}.</li><li>Click your old browser’s name and wait until the button says {{Imported}}.</li></ol><figure class="pic" data-shot="import" data-alt="The import buttons in the settings"></figure><p>It works with Chrome, Edge, Brave, Vivaldi, Opera and Firefox. Only the ones on your computer are shown.</p>
<h2>From a bookmarks file</h2><p>Coming from another computer? Export your bookmarks there as an HTML file, open {{Bookmarks}} here with [[Ctrl+Shift+O]] and click {{Import}}.</p></div>
<div data-p="android"><h2>Bookmarks</h2><ol class="steps"><li>In your old browser, export the bookmarks as an HTML file.</li><li>In IngUn, tap ⋮, choose {{Settings}} and tap {{Import data}}.</li><li>Pick the file. Bookmarks you already have are not added twice.</li></ol></div>
<h2>Passwords</h2><p>Other browsers do not let apps read their passwords directly, so you export a CSV file first. You also need an unlocked <a href="#account">account on this device</a>.</p>
<ol class="steps"><li>Export the passwords from your old browser.<span data-p="windows mac linux"> In Chrome go to <code>chrome://password-manager/settings</code>, in Edge to <code>edge://wallet/passwords</code>, in Firefox to <code>about:logins</code>.</span></li><li data-p="windows mac linux">In IngUn, open the ☰ menu, choose {{Account and passwords}} and find {{Import passwords from a CSV file}}.</li><li data-p="android">In IngUn, tap ⋮, choose {{Settings}} and tap {{Import data}}.</li><li>Pick the CSV file, then delete it straight away.</li></ol>
<div class="warn"><b>Remember to delete the CSV file</b>It is not encrypted. Anyone who opens it can read your passwords.</div>` } },

{ id: "tabs", g: "daily", mood: "happy",
th: { t: "แท็บและหน้าต่าง", s: "เปิดหลายเว็บพร้อมกันโดยไม่หลงทาง", b: `
<div data-p="windows mac linux"><h2>เปิด ปิด และเรียกคืน</h2><ul><li>เปิดแท็บใหม่ด้วยปุ่ม + หรือ [[Ctrl+T]]</li><li>เปิดลิงก์ในแท็บใหม่ กด [[Ctrl]] ค้างแล้วคลิก หรือคลิกด้วยปุ่มกลางของเมาส์</li><li>ปิดแท็บด้วยปุ่ม × หรือ [[Ctrl+W]] คลิกปุ่มกลางบนแท็บก็ได้</li><li>ปิดผิดแท็บ กด [[Ctrl+Shift+T]] แท็บจะกลับมา</li><li>ลากแท็บซ้ายขวาเพื่อสลับที่</li></ul>
<h2>ปักหมุดแท็บที่ใช้ทั้งวัน</h2><p>คลิกขวาที่แท็บแล้วเลือก {{ปักหมุดแท็บ}} แท็บจะย่อเหลือไอคอนและย้ายไปซ้ายสุด แท็บที่ปักหมุดจะเตรียมพร้อมตั้งแต่เปิดโปรแกรม คลิกแล้วขึ้นทันที</p><p>เวลาที่ไม่ได้ดู แท็บนี้จะหยุดชั่วคราว จึงไม่มีการแจ้งเตือนจนกว่าจะคลิกกลับไป</p>
<h2>คลิกขวาที่แท็บได้อีก</h2><ul><li>{{ทำซ้ำแท็บ}} เปิดหน้าเดิมอีกแท็บ</li><li data-p="windows">{{ปิดเสียงแท็บ}} หรือคลิกรูปลำโพงบนแท็บ</li><li>{{พักแท็บนี้เพื่อคืน RAM}} ให้แท็บนั้นหยุดทำงานทันที</li><li>{{ปิดแท็บอื่น}} เหลือไว้แค่แท็บนี้กับแท็บที่ปักหมุด</li></ul>
<h2>เปิดโปรแกรมแล้วแท็บเดิมกลับมา</h2><p>ปิดโปรแกรมได้เลย ครั้งหน้าแท็บเดิมจะกลับมาให้ ถ้าไม่ต้องการ ปิด {{เปิดแท็บเดิมเมื่อเริ่มโปรแกรม}} ในการตั้งค่า</p></div>
<div data-p="android"><h2>ดูและสลับแท็บ</h2><ol class="steps"><li>แตะตัวเลขจำนวนแท็บด้านบน</li><li>แตะแท็บที่ต้องการ หรือแตะ × เพื่อปิด</li><li>แตะ + เพื่อเปิดแท็บใหม่</li></ol><figure class="pic" data-shot="android-tabs" data-alt="หน้ารวมแท็บบน Android"></figure>
<h2>ทางลัด</h2><ul><li>แตะค้างที่ตัวเลขจำนวนแท็บ เพื่อเปิดแท็บใหม่ทันที</li><li>แตะค้างที่ลิงก์ แล้วเลือก {{เปิดในแท็บใหม่}}</li><li>ปิดทั้งหมดพร้อมกันด้วย {{ปิดทุกแท็บ}} ด้านล่างของหน้ารวมแท็บ</li></ul></div>` },
en: { t: "Tabs and windows", s: "Keep many sites open without getting lost", b: `
<div data-p="windows mac linux"><h2>Open, close and bring back</h2><ul><li>Open a new tab with the + button or [[Ctrl+T]].</li><li>To open a link in a new tab, hold [[Ctrl]] and click, or click with the middle mouse button.</li><li>Close a tab with × or [[Ctrl+W]]. A middle click on the tab works too.</li><li>Closed the wrong one? Press [[Ctrl+Shift+T]] and it comes back.</li><li>Drag tabs left or right to reorder them.</li></ul>
<h2>Pin the tabs you use all day</h2><p>Right-click a tab and choose {{Pin tab}}. It shrinks to an icon at the far left. Pinned tabs get ready when the app starts, so they open at once.</p><p>While you look at something else they pause, so they send no notifications until you click them again.</p>
<h2>More on the right-click menu</h2><ul><li>{{Duplicate tab}} opens the same page again.</li><li data-p="windows">{{Mute tab}}, or click the speaker on the tab.</li><li>{{Put tab to sleep}} stops that tab at once.</li><li>{{Close other tabs}} leaves only this one and the pinned ones.</li></ul>
<h2>Your tabs come back next time</h2><p>Just close the app. The same tabs return when you open it again. To stop that, turn off {{Reopen my tabs on start}} in the settings.</p></div>
<div data-p="android"><h2>See and switch tabs</h2><ol class="steps"><li>Tap the tab count at the top.</li><li>Tap the tab you want, or × to close one.</li><li>Tap + to open a new tab.</li></ol><figure class="pic" data-shot="android-tabs" data-alt="The list of tabs on Android"></figure>
<h2>Shortcuts</h2><ul><li>Hold the tab count to open a new tab at once.</li><li>Hold a link and choose {{Open in new tab}}.</li><li>Close everything with {{Close all tabs}} at the bottom of the list.</li></ul></div>` } },

{ id: "address", g: "daily", mood: "look",
th: { t: "ค้นหาและเปิดเว็บ", s: "ช่องเดียว ทั้งที่อยู่เว็บและคำค้น", b: `
<h2>พิมพ์อะไรก็ได้ในช่องที่อยู่</h2><p>ถ้าพิมพ์ชื่อเว็บ เช่น <code>wikipedia.org</code> แอพจะเปิดเว็บนั้น ถ้าเป็นคำอื่น แอพจะค้นหาให้</p><div data-demo="address"></div>
<h2>รายการแนะนำ</h2><p data-p="windows mac linux">ระหว่างพิมพ์ จะมีบุ๊กมาร์กและเว็บที่เคยเข้าขึ้นมาให้เลือก ใช้ [[↑]] [[↓]] เลื่อน แล้วกด [[Enter]]</p><p data-p="android">ระหว่างพิมพ์ จะมีบุ๊กมาร์กและเว็บที่เคยเข้าขึ้นมาให้แตะ</p><figure class="pic" data-p="windows mac linux" data-shot="address" data-alt="รายการแนะนำใต้ช่องที่อยู่"></figure>
<h2>เปลี่ยนเครื่องมือค้นหา</h2><p>เปิด {{การตั้งค่า}} แล้วเลือก {{เครื่องมือค้นหา}} มี Google, DuckDuckGo, Bing, Brave Search และ Startpage</p>
<h2>ดูว่าการเชื่อมต่อปลอดภัยไหม</h2><p>รูปแม่กุญแจหน้าที่อยู่แปลว่าการเชื่อมต่อเข้ารหัส ถ้าเป็นรูปสามเหลี่ยมเตือน อย่ากรอกรหัสผ่านหรือข้อมูลบัตรในหน้านั้น</p>` },
en: { t: "Search and open sites", s: "One box for addresses and searches", b: `
<h2>Type anything in the address bar</h2><p>Type a site’s name, such as <code>wikipedia.org</code>, and the app opens it. Anything else becomes a search.</p><div data-demo="address"></div>
<h2>Suggestions</h2><p data-p="windows mac linux">While you type, bookmarks and sites you visited appear below. Move with [[↑]] [[↓]] and press [[Enter]].</p><p data-p="android">While you type, bookmarks and sites you visited appear below. Tap one to open it.</p><figure class="pic" data-p="windows mac linux" data-shot="address" data-alt="Suggestions under the address bar"></figure>
<h2>Change the search engine</h2><p>Open {{Settings}} and choose {{Search engine}}: Google, DuckDuckGo, Bing, Brave Search or Startpage.</p>
<h2>Is the connection safe?</h2><p>A padlock before the address means the connection is encrypted. If you see a warning triangle, do not enter passwords or card details on that page.</p>` } },

{ id: "bookmarks", g: "daily", mood: "happy",
th: { t: "บุ๊กมาร์กและประวัติ", s: "เก็บหน้าที่ชอบ และหาหน้าที่เคยเปิด", b: `
<h2>เก็บหน้าที่ชอบ</h2><p data-p="windows mac linux">กดรูปดาวในช่องที่อยู่ หรือ [[Ctrl+D]] ดาวจะเปลี่ยนเป็นสีส้ม กดอีกครั้งเพื่อเอาออก หน้าที่เก็บไว้จะอยู่บนแถบใต้ช่องที่อยู่</p><p data-p="android">แตะ ⋮ แล้วเลือก {{บันทึกบุ๊กมาร์ก}} ถ้าจะเอาออก เลือก {{ลบบุ๊กมาร์ก}} ที่เดิม</p>
<h2>จัดการบุ๊กมาร์ก</h2><p data-p="windows mac linux">กด [[Ctrl+Shift+O]] เพื่อแก้ชื่อ ลบ {{นำเข้า}} หรือ {{ส่งออก}} เป็นไฟล์ ถ้าอยากให้หน้าจอโล่งขึ้น กด [[Ctrl+Shift+B]] เพื่อซ่อนแถบบุ๊กมาร์ก</p><p data-p="android">แตะ ⋮ แล้วเลือก {{บุ๊กมาร์ก}} พิมพ์ค้นหาได้ แตะ × เพื่อลบ</p>
<h2>หาหน้าที่เคยเปิด</h2><p data-p="windows mac linux">กด [[Ctrl+H]] แล้วพิมพ์คำที่จำได้ในช่อง {{ค้นหาประวัติ}} ลบทีละรายการด้วย × หรือกด {{ล้างประวัติ}} เพื่อลบทั้งหมด</p><p data-p="android">แตะ ⋮ แล้วเลือก {{ประวัติ}} พิมพ์คำที่จำได้ แตะ × เพื่อลบทีละรายการ หรือ {{ล้าง}} เพื่อลบทั้งหมด</p>
<div class="tip"><b>จำชื่อเว็บไม่ได้ใช่ไหม</b>พิมพ์คำที่จำได้ในช่องที่อยู่ก็พอ แอพหาให้จากชื่อหน้าด้วย ไม่ใช่แค่ที่อยู่</div>` },
en: { t: "Bookmarks and history", s: "Keep pages you like and find pages you saw", b: `
<h2>Keep a page</h2><p data-p="windows mac linux">Click the star in the address bar, or press [[Ctrl+D]]. The star turns orange. Click again to remove it. Your bookmarks sit on the bar under the address.</p><p data-p="android">Tap ⋮ and choose {{Add bookmark}}. To remove it, choose {{Remove bookmark}} in the same place.</p>
<h2>Manage bookmarks</h2><p data-p="windows mac linux">Press [[Ctrl+Shift+O]] to rename, remove, {{Import}} or {{Export}} them. For a tidier window, press [[Ctrl+Shift+B]] to hide the bookmarks bar.</p><p data-p="android">Tap ⋮ and choose {{Bookmarks}}. Type to search, or tap × to remove one.</p>
<h2>Find a page you saw before</h2><p data-p="windows mac linux">Press [[Ctrl+H]] and type a word you remember in {{Search history}}. Remove single pages with ×, or everything with {{Clear history}}.</p><p data-p="android">Tap ⋮ and choose {{History}}. Type a word you remember. Tap × to remove one page, or {{Clear}} to remove them all.</p>
<div class="tip"><b>Forgot the site’s name?</b>Type any word you remember in the address bar. The app looks at page titles too, not only addresses.</div>` } },

{ id: "downloads", g: "daily", mood: "open",
th: { t: "ดาวน์โหลดไฟล์", s: "รู้ตลอดว่าไฟล์ไปถึงไหนและอยู่ที่ไหน", b: `
<div data-p="windows mac linux"><h2>ดูความคืบหน้า</h2><p>ระหว่างโหลด วงแหวนรอบปุ่มดาวน์โหลดจะค่อยๆ เต็ม กดปุ่มเพื่อดู 5 ไฟล์ล่าสุด</p><figure class="pic" data-shot="downloads" data-alt="เมนูดาวน์โหลดล่าสุด"></figure><ul><li>คลิกชื่อไฟล์เพื่อเปิด</li><li>กดรูปโฟลเดอร์เพื่อดูว่าไฟล์อยู่ตรงไหน</li><li>กด × ระหว่างโหลดเพื่อยกเลิก</li></ul>
<h2>ดูทั้งหมดและค้นหา</h2><p>กด [[Ctrl+J]] หรือ {{ดูรายการดาวน์โหลดทั้งหมด}} พิมพ์ชื่อไฟล์หรือชื่อเว็บเพื่อค้นหา ปุ่ม {{ล้างรายการ}} ลบแค่รายการ ไฟล์จริงยังอยู่ในเครื่อง</p>
<h2>เปลี่ยนที่เก็บไฟล์</h2><p>เปิด {{การตั้งค่า}} หา {{โฟลเดอร์ดาวน์โหลด}} แล้วกด {{เลือก…}}</p><h2>ส่งต่อให้แอพ IngUn อื่น</h2><p>ถ้าเครื่องนี้ติดตั้ง IngUn Explorer, IngUn Compress หรือ IngUn Media ไว้ ปุ่มของแอพนั้นจะขึ้นข้างไฟล์เอง ใช้เปิดโฟลเดอร์ แตกหรือบีบอัดไฟล์ และเล่นเพลงกับวิดีโอ ปิดเป็นรายแอพได้ที่ {{การตั้งค่า}} หัวข้อ {{แอพ IngUn}}</p></div>
<div data-p="android"><h2>โหลดไฟล์</h2><p>แตะลิงก์ของไฟล์ ความคืบหน้าจะขึ้นในการแจ้งเตือนของเครื่อง ไฟล์อยู่ในโฟลเดอร์ Download</p><h2>เก็บรูปจากหน้าเว็บ</h2><p>แตะค้างที่รูป แล้วเลือก {{บันทึกรูปภาพ}}</p><h2>ดูไฟล์ที่โหลดไว้</h2><p>แตะ ⋮ แล้วเลือก {{ดาวน์โหลด}} แตะชื่อไฟล์เพื่อเปิด หรือแตะ ⋮ ข้างไฟล์เพื่อแชร์หรือส่งต่อให้แอพ IngUn อื่นที่ติดตั้งไว้ ไฟล์ที่กำลังโหลดยกเลิกได้จากหน้านี้ {{ล้างรายการ}} ล้างเฉพาะรายการ ไฟล์ยังอยู่ในเครื่อง ปุ่มรูปโฟลเดอร์เปิดแอพไฟล์ของเครื่อง</p></div>` },
en: { t: "Download files", s: "Always know how far a file is and where it went", b: `
<div data-p="windows mac linux"><h2>Follow the progress</h2><p>While a file loads, the ring around the downloads button fills up. Click the button to see the last 5 files.</p><figure class="pic" data-shot="downloads" data-alt="The recent downloads menu"></figure><ul><li>Click a file’s name to open it.</li><li>Click the folder to see where it is.</li><li>Click × while it loads to cancel.</li></ul>
<h2>See and search them all</h2><p>Press [[Ctrl+J]] or click {{Show all downloads}}. Type a file or site name to search. {{Clear list}} only empties the list. The files stay on your computer.</p>
<h2>Change where files go</h2><p>Open {{Settings}}, find {{Download folder}} and click {{Choose…}}.</p><h2>Pass files to other IngUn apps</h2><p>If IngUn Explorer, IngUn Compress or IngUn Media is installed, its button appears beside each file it can use: to show the folder, unpack or compress, and play music and videos. Turn each app off under {{IngUn apps}} in {{Settings}}.</p></div>
<div data-p="android"><h2>Download a file</h2><p>Tap the file’s link. Progress shows in your phone’s notifications, and the file goes to the Download folder.</p><h2>Save a picture</h2><p>Hold the picture and choose {{Save image}}.</p><h2>Find your downloads</h2><p>Tap ⋮ and choose {{Downloads}}. Tap a name to open the file, or ⋮ beside it to share it or pass it to another IngUn app on the phone. You can also cancel a running download here. {{Clear list}} only clears the list, and the files stay on your phone. The folder button opens your phone’s files app.</p></div>` } },

{ id: "reading", g: "daily", mood: "wink",
th: { t: "อ่านหน้าเว็บให้สบายตา", s: "ขยาย ค้นหาคำ และดูแบบเต็มจอ", b: `
<h2>หาคำในหน้า</h2><p data-p="windows mac linux">กด [[Ctrl+F]] พิมพ์คำที่หา แล้วกด [[Enter]] เพื่อไปคำถัดไป กด [[Esc]] เมื่อเสร็จ</p><p data-p="android">แตะ ⋮ แล้วเลือก {{ค้นหาในหน้านี้}} ใช้ลูกศรเลื่อนไปทีละคำ</p>
<h2>ขยายและย่อ</h2><p data-p="windows mac linux">กด [[Ctrl++]] เพื่อขยาย [[Ctrl+-]] เพื่อย่อ แอพจำขนาดของแต่ละเว็บไว้ให้ ตัวเลขเปอร์เซ็นต์ในช่องที่อยู่คือขนาดตอนนี้ คลิกตัวเลขหรือกด [[Ctrl+0]] เพื่อกลับเป็นปกติ</p><p data-p="android">ใช้สองนิ้วถ่างออกเพื่อขยาย หุบเข้าเพื่อย่อ</p>
<div data-p="windows mac linux"><h2>เต็มจอ</h2><p>กด [[F11]] เพื่อให้หน้าเว็บเต็มจอ กดอีกครั้งเพื่อกลับ</p></div>
<div data-p="android"><h2>ขอดูเว็บแบบคอมพิวเตอร์</h2><p>แตะ ⋮ แล้วเลือก {{เว็บแบบเดสก์ท็อป}} เหมาะกับเว็บที่หน้ามือถือมีเมนูไม่ครบ</p><h2>พื้นมืดทั้งเว็บ</h2><p>ใน {{การตั้งค่า}} เปิด {{ปรับเว็บพื้นสว่างให้มืดเมื่อใช้ธีมมืด}} อ่านตอนกลางคืนสบายตาขึ้น</p><h2>วางเว็บไว้หน้าจอหลัก</h2><p>แตะ ⋮ แล้วเลือก {{เพิ่มลงหน้าจอหลัก}} ครั้งหน้าเปิดได้จากไอคอนเลย</p></div>` },
en: { t: "Read in comfort", s: "Zoom, find words and go full screen", b: `
<h2>Find words on a page</h2><p data-p="windows mac linux">Press [[Ctrl+F]], type a word and press [[Enter]] for the next match. Press [[Esc]] when you are done.</p><p data-p="android">Tap ⋮ and choose {{Find in page}}. Use the arrows to move between matches.</p>
<h2>Bigger and smaller</h2><p data-p="windows mac linux">Press [[Ctrl++]] to zoom in and [[Ctrl+-]] to zoom out. The app remembers the size for each site. The percentage in the address bar is the size now. Click it or press [[Ctrl+0]] to go back to normal.</p><p data-p="android">Spread two fingers to zoom in, pinch to zoom out.</p>
<div data-p="windows mac linux"><h2>Full screen</h2><p>Press [[F11]] to fill the screen with the page. Press it again to go back.</p></div>
<div data-p="android"><h2>Ask for the computer version</h2><p>Tap ⋮ and choose {{Desktop site}}. It helps when a site’s mobile page is missing some menus.</p><h2>Dark pages everywhere</h2><p>In {{Settings}}, turn on {{Darken light websites in dark theme}} for easier reading at night.</p><h2>Put a site on the home screen</h2><p>Tap ⋮ and choose {{Add to Home screen}}. Next time you can open it from its icon.</p></div>` } },

{ id: "capture", g: "keep", mood: "wow",
th: { t: "Capture หน้าเว็บ", s: "เก็บทั้งหน้าเป็นภาพหรือ PDF ในครั้งเดียว", b: `
<h2>เก็บหน้าที่เปิดอยู่</h2><ol class="steps"><li data-p="windows mac linux">กดรูปกล้อง หรือ [[Ctrl+Shift+S]]</li><li data-p="android">แตะ ⋮ แล้วเลือก {{Capture หน้าเว็บ}}</li><li>เลือกว่าจะเก็บทั้งหน้าหรือเฉพาะส่วนที่เห็น เป็นรูปภาพหรือ PDF</li><li data-p="windows mac linux">รอสักครู่ แถบด้านบนจะบอกชื่อไฟล์ กด {{เปิด}} หรือ {{เปิดโฟลเดอร์}} ได้เลย</li><li data-p="android">รอสักครู่ แอพจะบอกเมื่อบันทึกเสร็จ</li></ol>
<p>ไฟล์จะอยู่ใน<span data-p="windows mac linux">โฟลเดอร์ดาวน์โหลดของคุณ</span><span data-p="android">โฟลเดอร์ Download</span></p>
<h2>ทั้งหน้ากับส่วนที่เห็นต่างกันอย่างไร</h2><div data-demo="capture"></div>
<div class="tip"><b>เลือกแบบไหนดี</b>รูปภาพเหมาะกับการส่งในแชท ส่วน PDF เหมาะกับการพิมพ์หรือเก็บเป็นหลักฐาน เช่น ใบเสร็จ</div>` },
en: { t: "Capture a page", s: "Keep a whole page as a picture or PDF", b: `
<h2>Keep the page you are on</h2><ol class="steps"><li data-p="windows mac linux">Click the camera, or press [[Ctrl+Shift+S]].</li><li data-p="android">Tap ⋮ and choose {{Capture page}}.</li><li>Choose the whole page or only the visible part, as an image or a PDF.</li><li data-p="windows mac linux">Wait a moment. The bar at the top names the file. Click {{Open}} or {{Show in folder}}.</li><li data-p="android">Wait a moment. The app tells you when it is saved.</li></ol>
<p>The file goes to your <span data-p="windows mac linux">download folder</span><span data-p="android">Download folder</span>.</p>
<h2>Whole page or visible part?</h2><div data-demo="capture"></div>
<div class="tip"><b>Which one should I pick?</b>An image is handy for chats. A PDF is better for printing or keeping as proof, such as a receipt.</div>` } },

{ id: "print", g: "keep", mood: "open",
th: { t: "พิมพ์", s: "เห็นหน้ากระดาษก่อนพิมพ์จริง", b: `
<h2>พิมพ์หน้าที่เปิดอยู่</h2>
<div data-p="windows"><ol class="steps"><li>กดรูปเครื่องพิมพ์ หรือ [[Ctrl+P]]</li><li>เลือก {{เครื่องพิมพ์}} จำนวนชุด หน้าที่พิมพ์ และแนวกระดาษ ตัวอย่างจะเปลี่ยนตามทันที</li><li>กด {{พิมพ์}} หรือกด [[Enter]]</li></ol><p>ใน {{หน้าที่พิมพ์}} เลือก {{ระบุหน้า}} แล้วพิมพ์ เช่น <code>1-3, 5</code> ได้</p>
<h2>บันทึกเป็น PDF</h2><p>เลือก {{บันทึกเป็น PDF}} ในช่องเครื่องพิมพ์ แล้วกด {{บันทึก}}</p>
<h2>ใช้หน้าต่างพิมพ์เดิม</h2><p>ถ้าต้องตั้งค่าเฉพาะของเครื่องพิมพ์ กด {{ใช้หน้าต่างพิมพ์ของ Windows}} ถ้ากดปุ่มพิมพ์ที่อยู่ในหน้าเว็บเอง หน้าต่างของ Windows จะขึ้นมาแทนเช่นกัน</p></div>
<div data-p="mac"><ol class="steps"><li>กดรูปเครื่องพิมพ์ หรือ [[Ctrl+P]]</li><li>เลือกเครื่องพิมพ์และจำนวนชุดในหน้าต่างพิมพ์ของ macOS</li><li>กดพิมพ์ หรือเลือกบันทึกเป็น PDF ในหน้าต่างเดียวกัน</li></ol></div>
<div data-p="linux"><ol class="steps"><li>กดรูปเครื่องพิมพ์ หรือ [[Ctrl+P]]</li><li>เลือกเครื่องพิมพ์ หน้าที่พิมพ์ และจำนวนชุดในหน้าต่างพิมพ์ของระบบ</li><li>กดพิมพ์ หรือเลือก Print to File เพื่อบันทึกเป็น PDF</li></ol></div>
<div data-p="android"><ol class="steps"><li>แตะ ⋮ แล้วเลือก {{พิมพ์}}</li><li>เลือกเครื่องพิมพ์ในหน้าจอพิมพ์ของ Android หรือเลือกบันทึกเป็น PDF</li></ol></div>` },
en: { t: "Print", s: "See the paper before you print", b: `
<h2>Print the page you are on</h2>
<div data-p="windows"><ol class="steps"><li>Click the printer, or press [[Ctrl+P]].</li><li>Choose the {{Printer}}, copies, pages and orientation. The preview changes at once.</li><li>Click {{Print}} or press [[Enter]].</li></ol><p>Under {{Pages}}, choose {{Some pages}} and type something like <code>1-3, 5</code>.</p>
<h2>Save as PDF</h2><p>Choose {{Save as PDF}} in the printer list and click {{Save}}.</p>
<h2>Use the usual print window</h2><p>For settings that only your printer has, click {{Use the Windows print dialog}}. A print button inside a web page also opens the Windows dialog.</p></div>
<div data-p="mac"><ol class="steps"><li>Click the printer, or press [[Ctrl+P]].</li><li>Choose the printer and copies in the macOS print window.</li><li>Print, or save as PDF from the same window.</li></ol></div>
<div data-p="linux"><ol class="steps"><li>Click the printer, or press [[Ctrl+P]].</li><li>Choose the printer, pages and copies in the print window of your system.</li><li>Print, or choose Print to File to save as PDF.</li></ol></div>
<div data-p="android"><ol class="steps"><li>Tap ⋮ and choose {{Print}}.</li><li>Choose a printer on Android’s print screen, or save as PDF.</li></ol></div>` } },

{ id: "pdf", g: "keep", mood: "wow",
th: { t: "เปิดและจัดหน้า PDF", s: "อ่าน รวม แยก ลบ และสลับหน้าได้ในแอพ", b: `
<h2>เปิดไฟล์ PDF</h2><p><span data-p="windows mac linux">คลิก</span><span data-p="android">แตะ</span>ลิงก์ PDF ในเว็บ ไฟล์จะเปิดในแอพ ไฟล์ที่ใส่รหัสผ่านไว้ก็เปิดได้ แอพจะถามรหัสให้<span data-p="mac"> บน Mac ใช้ตัวอ่าน PDF ของระบบ</span></p><p data-p="android">ในหน้า PDF มีปุ่มบันทึกและพิมพ์อยู่ด้านบน ยังค้นหาข้อความใน PDF ไม่ได้บน Android</p>
<div data-p="windows linux"><p>อยากให้ไฟล์ PDF ในเครื่องเปิดด้วย IngUn เสมอ ให้คลิกขวาที่ไฟล์ เลือก Open with แล้วตั้ง IngUn Browser เป็นโปรแกรมหลัก</p>
<h2>จัดหน้าในแถบภาพย่อ</h2><figure class="pic" data-shot="pdf" data-alt="แถบภาพย่อของหน้าอยู่ทางซ้าย ปุ่มจัดการอยู่ด้านบนของแถบ"></figure><ul><li>คลิกหน้าเพื่อเลือก กด [[Ctrl]] หรือ [[Shift]] ค้างเพื่อเลือกหลายหน้า</li><li>รวมไฟล์ กด + หรือลากไฟล์ PDF มาวางระหว่างหน้า</li><li>สลับลำดับ ลากหน้าไปวางที่ใหม่</li><li>ลบหน้าที่เลือก กดรูปถังขยะหรือ [[Del]]</li><li>แยกหน้าที่เลือกเป็นไฟล์ใหม่ กดรูปเอกสารที่มีลูกศร</li><li>พลาดเมื่อไร กด [[Ctrl+Z]]</li></ul><p>เสร็จแล้วกด {{บันทึกเป็นไฟล์ใหม่}} ไฟล์เดิมไม่ถูกแก้</p>
<h2>ลองจัดหน้าดู</h2><div data-demo="pdf"></div></div>
<div class="warn" data-p="mac android"><b>รวมและแยกหน้าใช้ได้บน Windows และ Linux</b>เครื่องมือจัดหน้า PDF ยังมีเฉพาะสองรุ่นนี้ เลือก Windows ด้านบนเพื่ออ่านวิธีใช้</div>` },
en: { t: "Open and arrange PDFs", s: "Read, merge, split, delete and reorder pages", b: `
<h2>Open a PDF</h2><p><span data-p="windows mac linux">Click</span><span data-p="android">Tap</span> a PDF link on a site and it opens in the app. Files with a password work too. The app asks you for it.<span data-p="mac"> On a Mac it uses the system’s PDF viewer.</span></p><p data-p="android">The PDF screen has save and print buttons at the top. You cannot search for text in a PDF on Android yet.</p>
<div data-p="windows linux"><p>To always open PDF files from your computer in IngUn, right-click one, choose Open with and make IngUn Browser the default.</p>
<h2>Arrange pages in the thumbnails</h2><figure class="pic" data-shot="pdf" data-alt="Page thumbnails on the left, with the tools above them"></figure><ul><li>Click a page to select it. Hold [[Ctrl]] or [[Shift]] to select more.</li><li>To merge files, click + or drop a PDF between two pages.</li><li>To reorder, drag a page to its new place.</li><li>To delete the selected pages, click the bin or press [[Del]].</li><li>To save the selected pages as a new file, click the document with an arrow.</li><li>Slipped? Press [[Ctrl+Z]].</li></ul><p>When you are done, click {{Save as a new file}}. The original is not changed.</p>
<h2>Try arranging some pages</h2><div data-demo="pdf"></div></div>
<div class="warn" data-p="mac android"><b>Merging and splitting work on Windows and Linux</b>The page tools are only in these versions for now. Choose Windows above to read how they work.</div>` } },

{ id: "privacy", g: "safe", mood: "wink",
th: { t: "บล็อกโฆษณาและท่องเว็บส่วนตัว", s: "ลดคนตามดู และไม่ทิ้งร่องรอยในเครื่อง", b: `
<h2>บล็อกโฆษณาและตัวติดตาม</h2><p>เปิดให้ตั้งแต่แรก หน้าเว็บจึงโหลดเร็วขึ้นและใช้ RAM น้อยลง</p><p data-p="windows mac linux">ถ้าเว็บไหนแสดงผลไม่ครบ กดรูปโล่เพื่อหยุดบล็อกเฉพาะเว็บนั้น กดอีกครั้งเพื่อกลับมาบล็อก</p><p data-p="android">ถ้าเว็บไหนแสดงผลไม่ครบ แตะ ⋮ แล้วเอาเครื่องหมายหน้า {{บล็อกโฆษณาในเว็บนี้}} ออก</p>
<h2>ซ่อนโฆษณาเว็บพนัน</h2><p>โฆษณาเว็บพนันในเว็บต่างๆ จะถูกซ่อน และหน้าเว็บเปิดเว็บพนันขึ้นมาเองไม่ได้ อาจมีบางชิ้นเล็ดลอดบ้าง ถ้าหยุดบล็อกโฆษณาในเว็บไหน ส่วนนี้จะหยุดในเว็บนั้นด้วย</p>
<h2>เตือนก่อนเข้าเว็บหลอกลวง</h2><p>ถ้าเว็บที่จะเปิดอยู่ในรายชื่อเว็บหลอกลวงและฟิชชิง แอพจะหยุดไว้ก่อนแล้วขึ้นหน้าเตือน กด {{ออกจากหน้านี้}} เพื่อกลับ รายชื่ออยู่ในแอพ จึงไม่มีการส่งที่อยู่เว็บที่คุณเปิดไปตรวจที่ใด</p><figure class="pic" data-p="windows mac linux" data-shot="crime" data-alt="หน้าเตือนก่อนเข้าเว็บหลอกลวง"></figure><p>รายชื่อมีไม่ครบทุกเว็บและอัปเดตพร้อมแอพรุ่นใหม่ ก่อนกรอกรหัสผ่านหรือโอนเงินจึงควรดูที่อยู่เว็บทุกครั้ง</p>
<div data-p="windows mac linux"><h2>หน้าต่างส่วนตัว</h2><p>กด [[Ctrl+Shift+P]] หน้าต่างสีม่วงเข้มจะเปิดขึ้น เมื่อปิดหน้าต่าง ประวัติและคุกกี้จะหายไป</p><figure class="pic" data-shot="private" data-alt="หน้าต่างส่วนตัวมีแถบสีม่วงเข้ม"></figure></div>
<div data-p="android"><h2>แท็บส่วนตัว</h2><p>แตะ ⋮ แล้วเลือก {{แท็บส่วนตัวใหม่}} คุกกี้จะถูกลบเมื่อปิดแท็บส่วนตัวสุดท้าย และแท็บนี้จะไม่ขึ้นในภาพหน้าจอหรือหน้าแอพล่าสุด</p></div>
<div class="warn"><b>ส่วนตัวแค่ในเครื่องนี้</b>ไฟล์ที่ดาวน์โหลดและบุ๊กมาร์กยังอยู่ ส่วนผู้ให้บริการอินเทอร์เน็ตและเว็บที่คุณเปิดยังเห็นการใช้งานได้</div>
<h2>ล้างข้อมูลการท่องเว็บ</h2><p>เปิด {{การตั้งค่า}} หา {{ล้างข้อมูลการท่องเว็บ}}<span data-p="windows mac linux"> แล้วกด {{ล้างข้อมูล}} สองครั้งเพื่อยืนยัน</span> ประวัติ คุกกี้ และแคชจะถูกลบ คุณจะออกจากระบบทุกเว็บ แต่รหัสผ่านในบัญชียังอยู่</p>` },
en: { t: "Block ads and browse privately", s: "Fewer eyes on you, no traces on this device", b: `
<h2>Block ads and trackers</h2><p>This is on from the start, so pages load faster and use less memory.</p><p data-p="windows mac linux">If a site looks broken, click the shield to stop blocking on that site only. Click again to turn it back on.</p><p data-p="android">If a site looks broken, tap ⋮ and untick {{Block ads on this site}}.</p>
<h2>Hide gambling ads</h2><p>Ads for gambling sites are hidden on other websites, and pages cannot open a gambling site by themselves. A few may still get through. If you stop blocking ads on a site, this stops there too.</p>
<h2>A warning before fraud sites</h2><p>If a site is on a list of fraud and phishing sites, the app stops before opening it and shows a warning. Press {{Leave this page}} to go back. The list is inside the app, so the addresses you open are not sent anywhere to be checked.</p><figure class="pic" data-p="windows mac linux" data-shot="crime" data-alt="The warning before a fraud site"></figure><p>The list cannot hold every bad site and is updated with new versions of the app. Always check the address before you enter a password or send money.</p>
<div data-p="windows mac linux"><h2>Private window</h2><p>Press [[Ctrl+Shift+P]]. A window with a deep purple bar opens. When you close it, its history and cookies are gone.</p><figure class="pic" data-shot="private" data-alt="A private window has a deep purple bar"></figure></div>
<div data-p="android"><h2>Private tab</h2><p>Tap ⋮ and choose {{New private tab}}. Its cookies are deleted when you close the last private tab, and it stays out of screenshots and the recent apps list.</p></div>
<div class="warn"><b>Private on this device only</b>Downloaded files and bookmarks stay. Your internet provider and the sites you open can still see your activity.</div>
<h2>Clear browsing data</h2><p>Open {{Settings}} and find {{Clear browsing data}}.<span data-p="windows mac linux"> Click {{Clear data}} twice to confirm.</span> History, cookies and cache are deleted and you are signed out of all sites. The passwords in your account stay.</p>` } },

{ id: "account", g: "safe", mood: "open",
th: { t: "สร้างบัญชีในเครื่อง", s: "ที่เก็บรหัสผ่านแบบเข้ารหัส อยู่ในเครื่องของคุณเท่านั้น", b: `
<h2>บัญชีนี้คืออะไร</h2><p>เป็นตู้นิรภัยในเครื่อง ใช้เก็บรหัสผ่านและกุญแจต่างๆ แบบเข้ารหัส ไม่ต้องใช้อีเมล และไม่มีการส่งข้อมูลไปที่เซิร์ฟเวอร์ใด</p>
<h2>อนุญาตให้เก็บก่อน</h2><p>เมื่อเปิดแอพครั้งแรก แอพจะถามว่าให้เก็บรหัสผ่านและกุญแจไหม ถ้าเลือก {{ไม่ให้เก็บ}} จะไม่มีการเก็บอะไร และใช้งานส่วนอื่นได้ครบ ถ้าจะใช้บัญชี ให้เลือก {{อนุญาตให้เก็บ}}</p><figure class="pic" data-p="windows mac linux" data-shot="consent" data-alt="คำถามเมื่อเปิดแอพครั้งแรก"></figure><p>เปลี่ยนใจได้ที่ {{เก็บรหัสผ่านและกุญแจ}} ในการตั้งค่า</p>
<div class="warn"><b>ปิดแล้วลบทันที</b>เมื่อปิดการเก็บ บัญชีและรหัสผ่านทั้งหมดในเครื่องจะถูกลบและกู้คืนไม่ได้ แอพจะบอกก่อนว่าจะลบอะไรบ้าง ส่วน<a href="#backup">ไฟล์สำรอง</a>ที่คุณสร้างไว้จะยังอยู่</div>
<h2>สร้างบัญชี</h2><ol class="steps"><li>เปิด <span data-p="windows mac linux">เมนู ☰</span><span data-p="android">เมนู ⋮</span> แล้วเลือก {{บัญชีและรหัสผ่าน}}</li><li>ตั้งชื่อบัญชีและรหัสผ่านอย่างน้อย 10 ตัวอักษร วลียาวที่จำง่ายปลอดภัยกว่ารหัสสั้นๆ</li><li>กด {{สร้างบัญชี}}</li><li>จดรหัสกู้คืนลงกระดาษ แล้วพิมพ์ 4 ตัวสุดท้ายเพื่อยืนยัน</li></ol><figure class="pic" data-p="windows mac linux" data-shot="account-new" data-alt="หน้าสร้างบัญชี"></figure>
<div class="warn"><b>รหัสกู้คืนแสดงครั้งเดียว</b>ถ้าลืมรหัสผ่าน รหัสนี้เป็นทางเดียวที่จะเปิดบัญชีได้ เก็บไว้นอกเครื่อง ไม่มีใครรีเซ็ตให้ได้ แม้แต่ผู้พัฒนาแอพ</div>
<h2>ล็อกและปลดล็อก</h2><p>บัญชีจะล็อกเองเมื่อไม่ได้ใช้ 15 นาที หรือกด <span data-p="windows mac linux">{{ล็อก}}</span><span data-p="android">{{ล็อกบัญชี}}</span> เองก็ได้</p><p data-p="windows">เปิด {{ปลดล็อกด้วย Windows Hello}} ไว้ แล้วครั้งหน้าใช้ใบหน้า ลายนิ้วมือ หรือ PIN แทนรหัสผ่านได้</p><p data-p="android">แตะ {{ปลดล็อกด้วยลายนิ้วมือหรือใบหน้า}} ไว้ แล้วครั้งหน้าไม่ต้องพิมพ์รหัสผ่าน</p>
<h2>ลืมรหัสผ่าน</h2><p data-p="windows mac linux">กด {{ลืมรหัสผ่าน ใช้รหัสกู้คืน}} พิมพ์รหัสกู้คืน แล้วตั้งรหัสผ่านใหม่</p><p data-p="android">พิมพ์รหัสกู้คืนลงในช่อง {{รหัสผ่านหรือรหัสกู้คืน}} แล้วเลือก {{เปลี่ยนรหัสผ่านของบัญชี}}</p>` },
en: { t: "Create an account on this device", s: "An encrypted place for passwords that never leaves your device", b: `
<h2>What is this account?</h2><p>It is a safe on your device that keeps passwords and keys encrypted. It needs no email address and sends nothing to any server.</p>
<h2>Allow it first</h2><p>The first time the app starts, it asks whether it may keep passwords and keys. If you choose {{Do not keep them}}, nothing is kept and everything else works. To use an account, choose {{Allow}}.</p><figure class="pic" data-p="windows mac linux" data-shot="consent" data-alt="The question at the first start"></figure><p>You can change your answer under {{Keep passwords and keys}} in the settings.</p>
<div class="warn"><b>Turning it off deletes at once</b>The account and every password on this device are deleted and cannot be brought back. The app first tells you what will go. A <a href="#backup">backup file</a> you made stays.</div>
<h2>Create it</h2><ol class="steps"><li>Open the <span data-p="windows mac linux">☰ menu</span><span data-p="android">⋮ menu</span> and choose {{Account and passwords}}.</li><li>Enter a name and a password of at least 10 characters. A long phrase you can remember is safer than a short password.</li><li>Press {{Create account}}.</li><li>Write the recovery code on paper, then type its last 4 characters to confirm.</li></ol><figure class="pic" data-p="windows mac linux" data-shot="account-new" data-alt="Creating an account"></figure>
<div class="warn"><b>The recovery code is shown only once</b>If you forget the password, this code is the only way in. Keep it away from this device. Nobody can reset it for you, not even the people who make the app.</div>
<h2>Lock and unlock</h2><p>The account locks itself after 15 minutes without use. You can also press <span data-p="windows mac linux">{{Lock}}</span><span data-p="android">{{Lock the account}}</span>.</p><p data-p="windows">Turn on {{Unlock with Windows Hello}} and next time you can use your face, fingerprint or PIN instead of the password.</p><p data-p="android">Tap {{Unlock with fingerprint or face}} and next time you will not need to type the password.</p>
<h2>Forgot the password?</h2><p data-p="windows mac linux">Click {{Forgot it? Use the recovery code}}, type the code and set a new password.</p><p data-p="android">Type the recovery code in {{Password or recovery code}}, then choose {{Change the account password}}.</p>` } },

{ id: "passwords", g: "safe", mood: "happy",
th: { t: "จำและกรอกรหัสผ่าน", s: "ไม่ต้องจำเอง และไม่ต้องใช้รหัสซ้ำทุกเว็บ", b: `
<p>ต้องมี<a href="#account">บัญชีในเครื่อง</a>และอนุญาตให้เก็บรหัสผ่านก่อน จึงจะเก็บรหัสผ่านไว้ในบัญชีได้</p>
<h2>บันทึกตอนเข้าสู่ระบบ</h2><p>เข้าสู่ระบบเว็บตามปกติ แอพจะถามว่าจะบันทึกรหัสผ่านไหม ถ้าไม่อยากให้ถามอีกกับเว็บนี้ เลือก {{ไม่บันทึกของเว็บนี้}}</p><figure class="pic" data-p="windows mac linux" data-shot="save-login" data-alt="แถบถามก่อนบันทึกรหัสผ่าน"></figure>
<h2>กรอกให้ครั้งหน้า</h2><p>เมื่อถึงหน้าเข้าสู่ระบบ <span data-p="windows mac linux">กด</span><span data-p="android">แตะ</span>รูปกุญแจในช่องที่อยู่ ถ้ามีหลายบัญชี แอพจะให้เลือก แอพกรอกให้เฉพาะเว็บที่ตรงกับที่บันทึกไว้ จึงช่วยกันเว็บปลอมได้</p>
<h2>ดู แก้ไข และเพิ่มเอง</h2><p>เปิด {{บัญชีและรหัสผ่าน}} จากเมนู</p><figure class="pic" data-p="windows mac linux" data-shot="account" data-alt="รหัสผ่านและกุญแจในบัญชี"></figure><ul data-p="windows mac linux"><li>รูปตาแสดงรหัส รูปกระดาษซ้อนคัดลอก รูปดินสอแก้ไข</li><li>{{เพิ่มรหัสผ่าน}} มีปุ่ม {{สุ่มรหัส}} ช่วยตั้งรหัสที่เดายาก</li><li>{{เพิ่มกุญแจ}} ใช้เก็บ API key หรือข้อความลับอื่น</li></ul><ul data-p="android"><li>แตะรายการเพื่อคัดลอก แสดง แก้ไข หรือลบ</li><li>{{เพิ่มรหัสผ่าน}} และ {{เพิ่มกุญแจ}} ใช้เพิ่มเอง</li></ul><p>รหัสที่คัดลอกจะถูกลบออกจากคลิปบอร์ดใน 30 วินาที</p>` },
en: { t: "Save and fill in passwords", s: "Nothing to remember, and no reason to reuse one", b: `
<p>You need an <a href="#account">account on this device</a>, and to allow keeping passwords, before any can be kept in it.</p>
<h2>Save when you sign in</h2><p>Sign in to a site as usual and the app asks whether to save the password. If you do not want to be asked again for that site, choose {{Never for this site}}.</p><figure class="pic" data-p="windows mac linux" data-shot="save-login" data-alt="The app asks before it saves a password"></figure>
<h2>Fill it in next time</h2><p>On a sign-in page, <span data-p="windows mac linux">click</span><span data-p="android">tap</span> the key in the address bar. If you have several logins, the app lets you pick. It only fills in on the site the password was saved for, which helps against fake sites.</p>
<h2>See, edit and add your own</h2><p>Open {{Account and passwords}} from the menu.</p><figure class="pic" data-p="windows mac linux" data-shot="account" data-alt="Passwords and keys in the account"></figure><ul data-p="windows mac linux"><li>The eye shows a password, the two sheets copy it and the pencil edits it.</li><li>{{Add password}} has a {{Generate}} button that makes one that is hard to guess.</li><li>{{Add key}} keeps API keys and other secret text.</li></ul><ul data-p="android"><li>Tap an entry to copy, show, edit or remove it.</li><li>Use {{Add password}} and {{Add key}} to add your own.</li></ul><p>A copied password leaves the clipboard after 30 seconds.</p>` } },

{ id: "backup", g: "safe", mood: "wow",
th: { t: "สำรองและย้ายเครื่อง", s: "เครื่องพังหรือเปลี่ยนเครื่อง ข้อมูลก็กลับมาได้", b: `
<div class="warn"><b>ตั้งไฟล์สำรองไว้ก่อน</b>บัญชีอยู่ในเครื่องนี้เท่านั้น ถ้าไม่มีไฟล์สำรองแล้วเครื่องถูกล้าง ข้อมูลในบัญชีจะหาย</div>
<h2>ตั้งไฟล์สำรอง</h2><ol class="steps"><li>เปิด {{บัญชีและรหัสผ่าน}} แล้วปลดล็อก</li><li data-p="windows mac linux">กด {{เลือกโฟลเดอร์สำรอง…}} แล้วเลือกโฟลเดอร์ใน USB, OneDrive หรือ Google Drive</li><li data-p="android">แตะ {{ไฟล์สำรองที่เข้ารหัส}} แล้วเลือกที่เก็บ เช่น Google Drive</li></ol><p>แอพจะสร้างไฟล์ .ingun ที่เข้ารหัสไว้ และอัปเดตให้เองเมื่อมีการเปลี่ยนแปลง ในไฟล์มีรหัสผ่าน บุ๊กมาร์ก และการตั้งค่า</p>
<h2>กู้คืนในเครื่องใหม่</h2><ol class="steps"><li>ติดตั้ง IngUn Browser ในเครื่องใหม่ แล้วเปิด {{บัญชีและรหัสผ่าน}}</li><li><span data-p="windows mac linux">กด</span><span data-p="android">แตะ</span> {{กู้คืนจากไฟล์สำรอง}} แล้วเลือกไฟล์ .ingun</li><li>ใส่รหัสผ่านของบัญชีเดิม หรือรหัสกู้คืน</li></ol><p>ไฟล์เดียวกันใช้ได้ทั้ง Windows, Mac และ Android</p>
<h2>เก็บอะไรไว้ที่ไหน</h2><ul><li>ไฟล์ .ingun เก็บไว้นอกเครื่อง</li><li>รหัสกู้คืน จดไว้บนกระดาษ แยกจากไฟล์</li></ul><p>มีครบสองอย่างนี้ ถึงเครื่องหายก็เปิดบัญชีได้</p>` },
en: { t: "Back up and change devices", s: "Broken or new device, your data comes back", b: `
<div class="warn"><b>Set up a backup first</b>The account exists only on this device. If the device is wiped and there is no backup, everything in the account is lost.</div>
<h2>Set up a backup</h2><ol class="steps"><li>Open {{Account and passwords}} and unlock it.</li><li data-p="windows mac linux">Click {{Choose a backup folder…}} and pick a folder on a USB drive, OneDrive or Google Drive.</li><li data-p="android">Tap {{Encrypted backup}} and choose a place such as Google Drive.</li></ol><p>The app makes an encrypted .ingun file and keeps it up to date by itself. It holds your passwords, bookmarks and settings.</p>
<h2>Restore on a new device</h2><ol class="steps"><li>Install IngUn Browser on the new device and open {{Account and passwords}}.</li><li><span data-p="windows mac linux">Click</span><span data-p="android">Tap</span> {{Restore from a backup}} and pick the .ingun file.</li><li>Enter the old account’s password or the recovery code.</li></ol><p>The same file works on Windows, Mac and Android.</p>
<h2>What to keep where</h2><ul><li>Keep the .ingun file away from this device.</li><li>Write the recovery code on paper, apart from the file.</li></ul><p>With both, you can open your account even if the device is lost.</p>` } },

{ id: "memory", g: "help", mood: "sleep",
th: { t: "ประหยัด RAM ด้วยแท็บที่พักได้", s: "แท็บที่ไม่ได้ดูจะหลับเอง แล้วคืน RAM ให้เครื่อง", b: `
<h2>แท็บหลับแล้วเป็นอย่างไร</h2><p>แท็บยังอยู่ที่เดิมแต่ไม่ใช้ RAM ของหน้าเว็บ <span data-p="windows mac linux">คลิก</span><span data-p="android">แตะ</span>แล้วหน้าจะโหลดใหม่ แท็บที่กำลังเล่นเสียงหรือมีข้อความที่คุณพิมพ์ค้างไว้จะไม่หลับ</p>
<div data-p="windows mac linux"><h2>ลองเลื่อนเวลาดู</h2><div data-demo="nap"></div></div>
<h2>เลือกระดับที่เหมาะกับคุณ</h2><p>เปิด {{การตั้งค่า}} แล้วหา {{พักแท็บที่ไม่ได้ใช้}}</p>
<figure class="pic" data-p="windows mac linux" data-shot="memory" data-alt="เลือกระดับการพักแท็บในการตั้งค่า"></figure>
<ul data-p="windows mac linux"><li>{{ประหยัดที่สุด}} พักหลังไม่ใช้ 1 นาที เหมาะกับเครื่อง RAM น้อย</li><li>{{สมดุล}} พักหลังไม่ใช้ 5 นาที เป็นค่าเริ่มต้น</li><li>{{ไม่พักแท็บ}} ทุกแท็บทำงานตลอด ใช้ RAM มากที่สุด</li></ul><p data-p="windows mac linux">ถ้าเปิดหลายแท็บพร้อมกัน แท็บที่ไม่ได้ดูนานที่สุดอาจหลับเร็วกว่านี้</p>
<ul data-p="android"><li>{{ประหยัด RAM ที่สุด (เปิดค้าง 1 แท็บ)}}</li><li>{{สมดุล (เปิดค้าง 3 แท็บ)}} เป็นค่าเริ่มต้น</li><li>{{ไม่พักแท็บ}}</li></ul>
<div data-p="windows mac linux"><h2>แท็บที่ปักหมุด</h2><p>แท็บที่ปักหมุดไม่หลับ แต่หยุดชั่วคราวไว้ใน RAM จึงกลับมาทันที ใช้เพิ่มราว 14 MB ต่อแท็บ ถ้าอยากประหยัดกว่านี้ ปิด {{เตรียมแท็บที่ปักหมุดไว้ให้พร้อม}}</p></div>` },
en: { t: "Save memory with sleeping tabs", s: "Tabs you are not using fall asleep and give memory back", b: `
<h2>What happens to a sleeping tab?</h2><p>It stays where it was but its page uses no memory. When you <span data-p="windows mac linux">click</span><span data-p="android">tap</span> it, the page loads again. Tabs that play sound or hold text you typed stay awake.</p>
<div data-p="windows mac linux"><h2>Move the clock and see</h2><div data-demo="nap"></div></div>
<h2>Pick a level that suits you</h2><p>Open {{Settings}} and find {{Put unused tabs to sleep}}.</p>
<figure class="pic" data-p="windows mac linux" data-shot="memory" data-alt="Choosing a level in the settings"></figure>
<ul data-p="windows mac linux"><li>{{Save the most}} sleeps after 1 minute. Good for computers with little memory.</li><li>{{Balanced}} sleeps after 5 minutes. This is how it starts.</li><li>{{Never}} keeps every tab working and uses the most memory.</li></ul><p data-p="windows mac linux">With many tabs open, the one you left longest ago may fall asleep sooner.</p>
<ul data-p="android"><li>{{Save the most memory (1 awake)}}</li><li>{{Balanced (3 awake)}} is how it starts.</li><li>{{Never}}</li></ul>
<div data-p="windows mac linux"><h2>Pinned tabs</h2><p>Pinned tabs do not sleep. They pause in memory, so they come back at once, for about 14 MB each. To save that too, turn off {{Keep pinned tabs ready}}.</p></div>` } },

{ id: "settings", g: "help", mood: "wink",
th: { t: "ปรับให้ถูกใจ", s: "ธีม ภาษา และหน้าแรก", b: `
<h2>เปิดการตั้งค่า</h2><p>เปิด <span data-p="windows mac linux">เมนู ☰</span><span data-p="android">เมนู ⋮</span> แล้วเลือก {{การตั้งค่า}} ทุกอย่างที่เปลี่ยนมีผลทันที ไม่ต้องกดบันทึก</p><figure class="pic" data-p="windows mac linux" data-shot="settings" data-alt="หน้าการตั้งค่า"></figure>
<h2>ธีมสว่างและมืด</h2><p>ใน {{ธีม}} เลือก {{สว่าง}} {{มืด}} หรือ {{ตามระบบ}} ให้เปลี่ยนตามเครื่อง</p>
<div data-p="windows mac linux"><h2>ภาษา</h2><p>ใน {{ภาษา}} เลือกไทยหรือ English</p><h2>หน้าแรก</h2><p>พิมพ์ที่อยู่เว็บใน {{หน้าแรก}} ถ้าเว้นว่างไว้ จะใช้หน้าเริ่มต้นของ IngUn</p></div>
<div data-p="android"><h2>ภาษา</h2><p>แอพใช้ภาษาเดียวกับเครื่อง</p></div>` },
en: { t: "Make it yours", s: "Theme, language and home page", b: `
<h2>Open the settings</h2><p>Open the <span data-p="windows mac linux">☰ menu</span><span data-p="android">⋮ menu</span> and choose {{Settings}}. Every change works at once, with nothing to save.</p><figure class="pic" data-p="windows mac linux" data-shot="settings" data-alt="The settings page"></figure>
<h2>Light and dark themes</h2><p>Under {{Theme}}, choose {{Light}}, {{Dark}} or {{Match system}} to follow your device.</p>
<div data-p="windows mac linux"><h2>Language</h2><p>Under {{Language}}, choose Thai or English.</p><h2>Home page</h2><p>Type an address in {{Home page}}. Leave it empty for the IngUn start page.</p></div>
<div data-p="android"><h2>Language</h2><p>The app follows your phone’s language.</p></div>` } },

{ id: "update", g: "help", mood: "happy",
th: { t: "อัปเดตเป็นรุ่นใหม่", s: "แอพบอกเองเมื่อมีรุ่นใหม่ อัปเดตได้ในแอพ", b: `
<div data-p="windows mac linux"><h2>เมื่อมีปุ่มอัปเดตขึ้นมา</h2><p>แอพตรวจหารุ่นใหม่หลังเปิดโปรแกรม แล้วตรวจอีกทุก 6 ชั่วโมง ถ้ามี ปุ่ม {{อัปเดต}} จะขึ้นที่มุมขวาบน</p><figure class="pic" data-shot="update" data-alt="หน้าต่างรุ่นใหม่ ข้อความในภาพเป็นตัวอย่าง"></figure>
<ol class="steps"><li>กดปุ่ม {{อัปเดต}} แล้วอ่านว่ามีอะไรเปลี่ยน</li><li>กด {{ดาวน์โหลด}} ระหว่างรอใช้งานต่อได้</li><li>ส่งข้อความหรือแบบฟอร์มที่พิมพ์ค้างไว้ให้เสร็จก่อน แล้วกด {{อัปเดต}} แอพจะปิดแล้วเปิดใหม่พร้อมแท็บเดิม</li></ol><p>ยังไม่พร้อมก็กด {{ปิด}} ได้ แอพจะถามอีกเมื่อเปิดครั้งหน้า</p>
<h2>อัปเดตเพื่อความปลอดภัย</h2><p>ถ้ารุ่นที่ใช้มีช่องโหว่ หน้าต่าง {{ต้องอัปเดตเพื่อความปลอดภัย}} จะบังหน้าเว็บและดาวน์โหลดให้เอง ต้องอัปเดตก่อนจึงใช้ต่อได้ ถ้าอัปเดตไม่สำเร็จ กด {{ลองอีกครั้ง}} หรือ {{ใช้ต่อโดยไม่อัปเดต}} ไปก่อนได้</p>
<h2>ตรวจเอง</h2><p>เปิด {{การตั้งค่า}} หัวข้อ {{เกี่ยวกับ}} แล้วกด {{ตรวจหาอัปเดต}}</p></div>
<div data-p="android"><h2>เมื่อมีปุ่มอัปเดตขึ้นมา</h2><p>ตั้งแต่รุ่น 0.10.0 แอพตรวจหารุ่นใหม่ให้เองทุก 6 ชั่วโมงขณะเปิดใช้ ถ้ามี ปุ่มลูกศรลงจะขึ้นข้างตัวเลขจำนวนแท็บ</p><ol class="steps"><li>แตะปุ่มนั้น อ่านว่ามีอะไรเปลี่ยน แล้วแตะ {{ดาวน์โหลด}}</li><li>แตะ {{อัปเดต}} ครั้งแรก Android จะให้เปิดสวิตช์อนุญาตให้แอพติดตั้งแอพก่อน เปิดแล้วย้อนกลับมา</li><li>ยืนยันในหน้าต่างของ Android แอพจะปิดระหว่างอัปเดต เปิดใหม่แล้วแท็บเดิมจะกลับมา</li></ol><h2>ตรวจเอง</h2><p>เปิด {{การตั้งค่า}} แล้วแตะ {{ตรวจหาอัปเดต}}</p><h2>รุ่นก่อน 0.10.0</h2><p>โหลดไฟล์จาก<a href="/#download">หน้าดาวน์โหลด</a> แล้วติดตั้งทับรุ่นเดิมอีกหนึ่งครั้ง</p></div>` },
en: { t: "Update to a new version", s: "The app tells you and updates itself", b: `
<div data-p="windows mac linux"><h2>When the update button appears</h2><p>The app looks for new versions after it starts, then every 6 hours. When there is one, an {{Update}} button appears at the top right.</p><figure class="pic" data-shot="update" data-alt="The new version window. The text in the picture is an example"></figure>
<ol class="steps"><li>Click {{Update}} and read what has changed.</li><li>Click {{Download}}. You can keep browsing while it loads.</li><li>Finish any message or form you are typing, then click {{Update}}. The app closes and opens again with your tabs.</li></ol><p>Not a good time? Click {{Close}}. The app asks again the next time it starts.</p>
<h2>Security updates</h2><p>If your version has a security problem, {{A security update is required}} covers the page and downloads by itself. You need to update before you carry on. If the update fails, click {{Try again}}, or {{Go on without it}} for now.</p>
<h2>Check for yourself</h2><p>Open {{Settings}}, go to {{About}} and click {{Check for updates}}.</p></div>
<div data-p="android"><h2>When the update button appears</h2><p>From version 0.10.0 on, the app looks for new versions every 6 hours while it is open. When there is one, a button with a down arrow appears next to the number of tabs.</p><ol class="steps"><li>Tap it, read what has changed, then tap {{Download}}.</li><li>Tap {{Update}}. The first time, Android wants you to allow the app to install apps. Turn that on and go back.</li><li>Confirm in Android’s window. The app closes while it is updated. Open it again to get your tabs back.</li></ol><h2>Check for yourself</h2><p>Open {{Settings}} and tap {{Check for updates}}.</p><h2>Versions before 0.10.0</h2><p>Get the file from the <a href="/#download">download page</a> and install it over the old version one more time.</p></div>` } },

{ id: "keys", g: "help", mood: "wow",
th: { t: "ปุ่มลัด", s: "ถ้าเคยใช้ Firefox มือจะจำได้เลย", b: `
<div data-p="windows mac linux"><h2>เกมทายปุ่มลัด</h2><div data-demo="quiz"></div><h2>ปุ่มลัดทั้งหมด</h2><div data-keys></div></div>
<div data-p="android"><h2>ทางลัดด้วยนิ้ว</h2><ul><li>แตะค้างที่ตัวเลขจำนวนแท็บ เปิดแท็บใหม่</li><li>แตะค้างที่ลิงก์ เปิดในแท็บใหม่ คัดลอก หรือแชร์</li><li>แตะค้างที่รูป บันทึกลงเครื่อง</li><li>ปุ่มหรือท่าย้อนกลับของเครื่อง ย้อนไปหน้าก่อน</li></ul><p>เลือก Windows หรือ Mac ด้านบนเพื่อดูปุ่มลัดบนแป้นพิมพ์</p></div>` },
en: { t: "Keyboard shortcuts", s: "If you know Firefox, you know these", b: `
<div data-p="windows mac linux"><h2>Shortcut quiz</h2><div data-demo="quiz"></div><h2>All shortcuts</h2><div data-keys></div></div>
<div data-p="android"><h2>Shortcuts for fingers</h2><ul><li>Hold the tab count to open a new tab.</li><li>Hold a link to open it in a new tab, copy it or share it.</li><li>Hold a picture to save it.</li><li>Use your phone’s back button or gesture to go back a page.</li></ul><p>Choose Windows or Mac above to see the keyboard shortcuts.</p></div>` } },

{ id: "faq", g: "help", mood: "look",
th: { t: "คำถามและวิธีแก้", s: "รวมเรื่องที่คนสงสัยบ่อย", b: `
<h2>หน้าเว็บมีปัญหา</h2>
<details><summary>หน้าเว็บแสดงไม่ครบ หรือปุ่มกดไม่ได้</summary><div data-p="windows mac linux"><p>กดรูปโล่เพื่อหยุดบล็อกโฆษณาในเว็บนี้ ถ้ายังไม่หาย กด [[Ctrl+Shift+R]] เพื่อโหลดใหม่ทั้งหมด</p></div><div data-p="android"><p>แตะ ⋮ แล้วเอาเครื่องหมายหน้า {{บล็อกโฆษณาในเว็บนี้}} ออก</p></div></details>
<details><summary>ขึ้นคำเตือนเรื่องใบรับรอง</summary><div><p>แปลว่าตรวจไม่ได้ว่าเว็บนี้เป็นตัวจริง ถ้าเป็นเว็บทั่วไป ให้ย้อนกลับ ถ้าเป็นเว็บภายในที่ทำงาน ให้ถามผู้ดูแลระบบก่อนเปิดต่อ</p></div></details>
<details><summary>เว็บที่รู้จักขึ้นหน้าเตือนว่าหลอกลวง</summary><div><p>รายชื่ออาจผิดได้ ตรวจที่อยู่เว็บให้แน่ใจก่อน ถ้าถูกต้องจริง กด {{รายชื่ออาจผิดได้ เข้าเว็บนี้เฉพาะครั้งนี้}} แล้วแจ้งเราได้ที่ GitHub ด้านล่าง</p></div></details>
<details><summary>แท็บโหลดหน้าใหม่เมื่อกลับมาดู</summary><div><p>แท็บนั้นหลับไปเพื่อคืน RAM <span data-p="windows mac linux">ปักหมุดแท็บที่ใช้บ่อย หรือ</span>เปลี่ยนระดับในบท<a href="#memory">ประหยัด RAM</a></p></div></details>
<div data-p="windows mac linux"><details><summary>แท็บที่ปักหมุดไม่แจ้งเตือน</summary><div><p>แท็บที่ปักหมุดจะหยุดชั่วคราวเมื่อไม่ได้ดู การแจ้งเตือนจะกลับมาเมื่อคลิกแท็บนั้น ถ้าต้องรอข้อความตลอด ให้ปิด {{เตรียมแท็บที่ปักหมุดไว้ให้พร้อม}} และเลือก {{ไม่พักแท็บ}}</p></div></details></div>
<h2>สิ่งที่ยังทำไม่ได้</h2>
<details><summary>ลงส่วนเสริมของ Chrome หรือ Firefox ได้ไหม</summary><div><p>ไม่ได้ เพราะแอพใช้ web engine ที่มากับเครื่อง ตัวแอพจึงเล็ก ส่วนการบล็อกโฆษณาและที่เก็บรหัสผ่านมีมาให้ในตัวแล้ว</p></div></details>
<details><summary>ใช้ Passkey ได้ไหม</summary><div><p data-p="windows">ได้ ผ่าน Windows Hello</p><p data-p="mac linux android">ยังไม่ได้ ตอนนี้ใช้ได้เฉพาะบน Windows ให้เข้าสู่ระบบด้วยรหัสผ่านไปก่อน</p></div></details>
<div data-p="mac"><details><summary>ปิดเสียงเฉพาะแท็บบน Mac ได้ไหม</summary><div><p>ยังไม่ได้ ให้หยุดเสียงในหน้าเว็บนั้นแทน</p></div></details></div>
<details><summary>บัญชีซิงก์ข้ามเครื่องเองไหม</summary><div><p>ไม่ ข้อมูลอยู่ในเครื่องของคุณเท่านั้น ถ้าจะใช้อีกเครื่อง ให้ย้ายด้วย<a href="#backup">ไฟล์สำรอง</a></p></div></details>
<h2>ยังแก้ไม่ได้</h2><p>แจ้งปัญหาได้ที่ <a href="https://github.com/erkawit/ingun-browser/issues">GitHub</a> บอกรุ่นของแอพด้วย ดูได้ใน{{การตั้งค่า}}<span data-p="windows mac linux"> หัวข้อ {{เกี่ยวกับ}}</span><span data-p="android"> ด้านล่างสุด</span> อย่าใส่รหัสผ่านหรือรหัสกู้คืนลงไป เพราะใครก็อ่านได้</p>` },
en: { t: "Questions and fixes", s: "What people ask most", b: `
<h2>Trouble with a page</h2>
<details><summary>A page looks broken, or a button does nothing</summary><div data-p="windows mac linux"><p>Click the shield to stop blocking ads on that site. If that does not help, press [[Ctrl+Shift+R]] to reload everything.</p></div><div data-p="android"><p>Tap ⋮ and untick {{Block ads on this site}}.</p></div></details>
<details><summary>I see a certificate warning</summary><div><p>It means the app cannot tell whether the site is genuine. On an ordinary site, go back. On an internal site at work, ask the people who run it before you continue.</p></div></details>
<details><summary>A site I know shows the fraud warning</summary><div><p>The list can be wrong. Check the address carefully first. If it is right, press {{The list can be wrong. Open the site this time}} and tell us on GitHub, linked below.</p></div></details>
<details><summary>A tab reloads when I come back to it</summary><div><p>It fell asleep to give memory back. <span data-p="windows mac linux">Pin the tabs you use often, or change</span><span data-p="android">Change</span> the level in <a href="#memory">Save memory</a>.</p></div></details>
<div data-p="windows mac linux"><details><summary>My pinned tab sends no notifications</summary><div><p>Pinned tabs pause while you look at something else. Notifications return when you click the tab. If you need them all the time, turn off {{Keep pinned tabs ready}} and choose {{Never}} for sleeping tabs.</p></div></details></div>
<h2>What it cannot do yet</h2>
<details><summary>Can I add Chrome or Firefox extensions?</summary><div><p>No. The app uses the web engine already on your device, which is why it is small. Ad blocking and a password store are built in.</p></div></details>
<details><summary>Do passkeys work?</summary><div><p data-p="windows">Yes, through Windows Hello.</p><p data-p="mac linux android">Not yet. For now they work only on Windows, so please sign in with a password.</p></div></details>
<div data-p="mac"><details><summary>Can I mute one tab on a Mac?</summary><div><p>Not yet. Pause the sound on the page itself.</p></div></details></div>
<details><summary>Does the account sync between devices?</summary><div><p>No. Your data stays on your own device. To use it on another one, move it with a <a href="#backup">backup file</a>.</p></div></details>
<h2>Still stuck?</h2><p>Tell us on <a href="https://github.com/erkawit/ingun-browser/issues">GitHub</a>. Include the app’s version, which is in {{Settings}}<span data-p="windows mac linux"> under {{About}}</span><span data-p="android"> at the very bottom</span>. Leave out passwords and recovery codes, because anyone can read what you post.</p>` } }
]
};
}
