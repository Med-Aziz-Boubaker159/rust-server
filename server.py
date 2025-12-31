from http.server import BaseHTTPRequestHandler, HTTPServer

class RequestHandler(BaseHTTPRequestHandler):
   protocol_version = 'HTTP/1.1' # Set the protocol version to HTTP/1.1

   def do_POST(self):
       content_length = int(self.headers['Content-Length'])
       post_data = self.rfile.read(content_length)
       print(f"\n\nReceived request: {post_data.decode('utf-8')}")
       self.send_response(200)
       self.send_header('Content-Length', len("Message received !")) # Set the Content-Length header
       self.end_headers()
       self.wfile.write("Message received !".encode('utf-8'))

def run(server_class=HTTPServer, handler_class=RequestHandler):
   server_address = ('localhost', 8000)
   httpd = server_class(server_address, handler_class)
   httpd.serve_forever()
   
run()   