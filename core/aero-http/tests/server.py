#!/usr/bin/env python3
"""aero-http 测试用的本地服务器，只跑在 127.0.0.1 上，不连外网。

用法：
    python3 server.py [port]     # port 省略或 0 表示随机端口
启动后第一行打印 PORT=<实际端口>，然后一直服务到被杀死。

路由：
    GET  /hello   -> 200 "hello from aero\\n"
    GET  /json    -> 200 '{"id": 7, "name": "aero"}'
    POST /echo    -> 200，原样回显请求体
    其它          -> 404 "not found\\n"
"""

import http.server
import sys


class Handler(http.server.BaseHTTPRequestHandler):
    def log_message(self, *args):
        # 测试输出要干净，别把访问日志混进去
        pass

    def _send(self, code, body):
        self.send_response(code)
        self.send_header("Content-Type", "text/plain; charset=utf-8")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def do_GET(self):
        if self.path == "/hello":
            self._send(200, b"hello from aero\n")
        elif self.path == "/json":
            self._send(200, b'{"id": 7, "name": "aero"}')
        else:
            self._send(404, b"not found\n")

    def do_POST(self):
        n = int(self.headers.get("Content-Length", "0"))
        body = self.rfile.read(n)
        self._send(200, body)


def main():
    port = int(sys.argv[1]) if len(sys.argv) > 1 else 0
    srv = http.server.ThreadingHTTPServer(("127.0.0.1", port), Handler)
    print("PORT=%d" % srv.server_address[1], flush=True)
    try:
        srv.serve_forever()
    except KeyboardInterrupt:
        pass
    finally:
        srv.server_close()


if __name__ == "__main__":
    main()
