#!/usr/bin/env python3
"""aero-net 测试用的本地回环服务器，只监听 127.0.0.1。

用法：
    python3 server.py [port]     # port 省略或 0 表示随机端口
启动后第一行打印 PORT=<实际端口>，然后一直服务到被杀死。

协议：
    accept 之后先发 "HELLO\\n"
    之后收到什么原样回显
    收到带 "BYE\\n" 的那一段就回显完关连接
"""

import socketserver
import sys


class Handler(socketserver.BaseRequestHandler):
    def handle(self):
        self.request.sendall(b"HELLO\n")
        while True:
            data = self.request.recv(4096)
            if not data:
                break
            self.request.sendall(data)
            if b"BYE\n" in data:
                break
        # 退出 handle 后 socketserver 关掉连接，客户端那边就能收到 EOF


class Server(socketserver.ThreadingTCPServer):
    allow_reuse_address = True
    daemon_threads = True


def main():
    port = int(sys.argv[1]) if len(sys.argv) > 1 else 0
    srv = Server(("127.0.0.1", port), Handler)
    print("PORT=%d" % srv.server_address[1], flush=True)
    try:
        srv.serve_forever()
    except KeyboardInterrupt:
        pass


main()
