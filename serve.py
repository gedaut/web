import http.server, os, functools

class Handler(http.server.SimpleHTTPRequestHandler):
    def translate_path(self, path):
        p = super().translate_path(path)
        return p + ".html" if os.path.isfile(p + ".html") else p

print('http://127.0.0.1:8000')
handler = functools.partial(Handler, directory="target/site")
http.server.ThreadingHTTPServer(("127.0.0.1", 8000), handler).serve_forever()
