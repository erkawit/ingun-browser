"""How the disk image looks: dmgbuild -s dmg.py -D app=<Install IngUn Browser.app> "IngUn Browser" <file.dmg>"""
import os

app = defines["app"]  # noqa: F821
assets = defines.get("assets", "assets")  # noqa: F821
format = "ULMO"
files = [app]
icon = os.path.join(assets, "icon.icns")
background = os.path.join(assets, "dmg.png")
icon_locations = {os.path.basename(app): (300, 235)}
window_rect = ((200, 180), (600, 400))
default_view = "icon-view"
show_status_bar = show_tab_view = show_toolbar = show_pathbar = show_sidebar = False
icon_size = 128
text_size = 13
