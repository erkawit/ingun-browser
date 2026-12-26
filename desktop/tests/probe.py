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
    def case(name,script,secs=8,page=site+"/page"):
        print("== "+name,flush=True)
        b.send("go",text=page); time.sleep(2.5)
        n=len(b.dump()["downloads"])
        try: b.eval(script+";1")
        except Exception as e: print("  eval",repr(e))
        end=time.time()+secs
        while time.time()<end:
            d=b.dump(); new=d["downloads"][n:]
            if new and all(x["state"]!="active" for x in new): break
            time.sleep(.3)
        d=b.dump()
        print("  ->",[(x["state"],os.path.basename(x["path"]),os.path.exists(x["path"]) and os.path.getsize(x["path"])) for x in d["downloads"][n:]] or "NO DOWNLOAD", "tabs",[(t["title"],t["url"]) for t in d["dump"]["tabs"]],flush=True)
        for t in d["dump"]["tabs"][1:]: b.send("close",id=t["id"])
        time.sleep(.5)
    link=lambda u,t="":f"(()=>{{const a=document.createElement('a');a.href='{u}';{t}document.body.append(a);a.click()}})()"
    new="a.target='_blank';"
    for e in ("docx","xlsx","doc","xls","exe","msi","zip","csv"):
        case(f"plain {e}",link(f"/plain/p.{e}"))
        case(f"attachment {e}",link(f"/att/a.{e}"))
        case(f"new tab {e}",link(f"/att/n.{e}",new))
    for e in ("xlsx","exe"):
        case(f"one time, same tab {e}",link(f"/once/s.{e}"))
        case(f"one time, new tab {e}",link(f"/once/n.{e}",new))
        case(f"referer, new tab {e}",link(f"/ref/n.{e}",new))
        case(f"cut {e}",link(f"/cut/c.{e}"),25)
    form=lambda t,u:f"(()=>{{const f=document.createElement('form');f.method='post';f.action='{u}';f.target='{t}';document.body.append(f);f.submit()}})()"
    case("post same",form("","/att/post.xlsx")); case("post new tab",form("_blank","/att/post2.xlsx"))
    case("iframe",f"(()=>{{const f=document.createElement('iframe');f.src='/att/frame.xlsx';document.body.append(f)}})()")
    case("blob",link("x","a.href=URL.createObjectURL(new Blob(['x'.repeat(5000)],{type:'"+XLSX+"'}));a.download='blob.xlsx';"))
    case("blob revoked",link("x","const u=a.href=URL.createObjectURL(new Blob(['x'.repeat(5000)]));a.download='blob2.xlsx';setTimeout(()=>URL.revokeObjectURL(u),0);"))
    case("data",link("data:application/octet-stream;base64,AAAA","a.download='data.xlsx';"))
    case("download attr",link("/plain/attr.docx","a.download='';"))
    case("two of one name","fetch('/page');"+link("/att/same.xlsx")+";setTimeout(()=>"+link("/att/same.xlsx")+",30)")
    for u in ("https://www.7-zip.org/a/7z2408-x64.exe","https://github.com/notepad-plus-plus/notepad-plus-plus/releases/download/v8.7.1/npp.8.7.1.Installer.x64.exe","https://www.python.org/ftp/python/3.13.1/python-3.13.1-amd64.exe","https://the.earth.li/~sgtatham/putty/latest/w64/putty-64bit-0.83-installer.msi","https://calibre-ebook.com/downloads/demos/demo.docx","https://go.microsoft.com/fwlink/?LinkID=521962"):
        case("real "+u,link(u),60); case("real new tab "+u,link(u,new),60)
    b.quit()
main()
