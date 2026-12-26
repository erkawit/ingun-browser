import sys, os, pathlib, tempfile, threading, http.server, time, json
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import e2e
DOCX="application/vnd.openxmlformats-officedocument.wordprocessingml.document"
XLSX="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"
seen={}
class H(http.server.BaseHTTPRequestHandler):
    protocol_version="HTTP/1.1"
    def log_message(self,*a): pass
    def do_POST(self):
        self.rfile.read(int(self.headers.get("Content-Length",0))); self.do_GET()
    def do_GET(self):
        path,_,q=self.path.partition("?")
        seen[path]=seen.get(path,0)+1
        print("  server", self.command, self.path, "n=%d"%seen[path], "referer=",self.headers.get("Referer"), "cookie=",self.headers.get("Cookie"), "range=",self.headers.get("Range"), flush=True)
        def out(code,kind,body,**h):
            self.send_response(code); self.send_header("Content-Type",kind); self.send_header("Content-Length",str(len(body)))
            for k,v in h.items(): self.send_header(k.replace("_","-"),v)
            self.end_headers(); self.wfile.write(body)
        name=path.rsplit("/",1)[1]
        kind={"docx":DOCX,"xlsx":XLSX,"doc":"application/msword","xls":"application/vnd.ms-excel","exe":"application/x-msdownload","msi":"application/x-msi","csv":"text/csv","zip":"application/zip"}.get(name.rsplit(".",1)[-1],"application/octet-stream")
        body=(b"MZ" if name.endswith("exe") else b"PK\3\4")+os.urandom(200000)
        if path=="/page":
            return out(200,"text/html",("<title>Page</title><body>").encode())
        if path.startswith("/plain/"): return out(200,kind,body)
        if path.startswith("/att/"): return out(200,kind,body,Content_Disposition=f'attachment; filename="{name}"')
        if path.startswith("/once/"):
            if seen[path]>1: return out(403,"text/html",b"<title>Used</title>used")
            return out(200,kind,body,Content_Disposition=f'attachment; filename="{name}"')
        if path.startswith("/ref/"):
            if "/page" not in (self.headers.get("Referer") or ""): return out(403,"text/html",b"<title>NoRef</title>")
            return out(200,kind,body,Content_Disposition=f'attachment; filename="{name}"')
        if path.startswith("/chunk/"):
            self.send_response(200); self.send_header("Content-Type",kind); self.send_header("Transfer-Encoding","chunked"); self.send_header("Content-Disposition",f'attachment; filename="{name}"'); self.end_headers()
            for _ in range(5): self.wfile.write(b"186a0\r\n"+b"x"*100000+b"\r\n"); self.wfile.flush(); time.sleep(1)
            self.wfile.write(b"0\r\n\r\n"); return
        if path.startswith("/broken/"):
            self.send_response(200); self.send_header("Content-Type",kind); self.send_header("Content-Length","500000"); self.send_header("Content-Disposition",f'attachment; filename="{name}"'); self.end_headers()
            self.wfile.write(b"x"*100000); self.wfile.flush(); self.close_connection=True; return
        if path.startswith("/slow/"):
            self.send_response(200); self.send_header("Content-Type",kind); self.send_header("Content-Length","500000"); self.send_header("Content-Disposition",f'attachment; filename="{name}"'); self.end_headers()
            for _ in range(5): self.wfile.write(b"x"*100000); self.wfile.flush(); time.sleep(1)
            return
        if path.startswith("/cut/"):
            r=self.headers.get("Range"); data=b"x"*400000
            if r:
                n=int(r[6:].split("-")[0]); self.send_response(206); self.send_header("Content-Range",f"bytes {n}-399999/400000"); data=data[n:]
            else: self.send_response(200)
            for k,v in {"Content-Type":kind,"Content-Length":len(data),"Accept-Ranges":"bytes","ETag":'"a"',"Last-Modified":"Mon, 01 Jan 2024 00:00:00 GMT","Content-Disposition":f'attachment; filename="{name}"'}.items(): self.send_header(k,str(v))
            self.end_headers(); self.wfile.write(data if r else data[:200000]); self.wfile.flush(); self.close_connection=True; return
        out(404,"text/html",b"no")
def main():
    srv=http.server.ThreadingHTTPServer(("127.0.0.1",0),H); threading.Thread(target=srv.serve_forever,daemon=True).start()
    site=f"http://127.0.0.1:{srv.server_port}"
    root=pathlib.Path(tempfile.mkdtemp()); dl=root/"dl"; dl.mkdir()
    b=e2e.Browser(os.path.abspath(sys.argv[1]), root/"p")
    b.wait("ready",lambda d:True); time.sleep(3)
    b.eval("$('consentNo').click(),1",ui=True); time.sleep(1)
    b.send("set",key="download_dir",value=str(dl)); time.sleep(1)
    import ctypes, msvcrt
    k=ctypes.WinDLL("kernel32",use_last_error=True); k.CreateFileW.restype=ctypes.c_void_p
    def lock(path):
        h=k.CreateFileW(str(path),0x40000000,0,None,3,0,None); e=ctypes.get_last_error()
        if h in (None,ctypes.c_void_p(-1).value): return "err%d"%e
        k.CloseHandle(ctypes.c_void_p(h)); return "free"
    def zone(path):
        try: return open(str(path)+":Zone.Identifier","rb").read()[:60]
        except OSError as e: return "none(%s)"%e.errno
    new="a.target='_blank';"
    link=lambda u,t="":f"(()=>{{const a=document.createElement('a');a.href='{u}';{t}document.body.append(a);a.click()}})()"
    G="https://www.7-zip.org/a/7z2408-x64.exe"; D="https://demo.smartscreen.msft.net/download/known/knownmalicious.exe"
    def case(name,url,t,do,watch=9):
        print("== "+name,do,flush=True)
        b.send("go",text=site+"/page"); time.sleep(2.5); n=len(b.dump()["downloads"]); b.eval(link(url,t)+";1"); t0=time.time(); last=None; acted=False
        while time.time()-t0<watch+6:
            d=b.dump()["downloads"][n:]
            if d:
                p=d[0]["path"]; now=(d[0]["state"],os.path.exists(p) and os.path.getsize(p),zone(p),lock(p) if time.time()-t0>1 else "")
                if now!=last: print("  %.1f"%(time.time()-t0),now,flush=True); last=now
                if not acted and time.time()-t0>watch: acted=True; b.send(do,id=d[0]["id"]); print("  sent",do,flush=True)
            time.sleep(.2)
    K="downloadKeep"; S="downloadStop"
    case("new keep","/att/l.exe",new,K,6); case("new keep again","/att/l.exe",new,K,6); case("same keep","/att/l.exe","",K,9); case("new known",G,new,"nothing",1)
    for e in "exe msi msix appx com scr dll sys bat cmd ps1 vbs js wsf hta msc jar reg inf lnk url chm iso img vhd application zip 7z rar cab gz docx docm dotm xlsx xlsm xlam xll ppt pptm doc xls rtf csv pdf html svg xml txt json apk dmg pkg deb py sh ttf mp4 jpg epub one torrent ics bin".split():
        b.send("go",text=site+"/page?"+e); time.sleep(1.5); b.eval(link("/att/t."+e,new)+";1"); time.sleep(2.5)
    print([(pathlib.Path(x["path"]).name,x["state"]) for x in b.dump()["downloads"]],flush=True)
    before={p.name for p in dl.iterdir()}; print("BEFORE",sorted(p.name for p in dl.iterdir()),flush=True); b.quit(); time.sleep(5); after={p.name for p in dl.iterdir()}; print("GONE",sorted(before-after),"KEPT",sorted(after),flush=True)
main()
