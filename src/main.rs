use std::{net::{TcpListener, TcpStream}, io::{Write, BufReader, BufRead, Read}};

use http::{request::Builder, Version};

fn main() {
    let listener = TcpListener::bind("127.0.0.1:7878").unwrap();
   
   // let mut _listener2 = TcpListener::bind("localhost:8000").unwrap();
   // let h2: &String ;
    for stream in listener.incoming() {
        let stream = stream.unwrap();

        handle_connection(stream);
    
    } 
}

fn handle_connection(mut stream: TcpStream){
    

   //the body of the requste     
   let reader = BufReader::new(stream.try_clone().unwrap());
   
   //println!("Received body: {}", body);
  let status_line = "HTTP/1.1 200 OK";
   let contents = body_req_res(reader); 
    //let length = contents.len();
    print!("content1 :{}\n",contents);


       if let Ok(mut _stream2) = TcpStream::connect("localhost:8000") {
            println!("Connected to the server!\n");
            let request_str = body_request(contents.to_string());
            //print!("{}",request_str);
            let _write_all = _stream2.write_all(request_str.to_string().as_bytes());
            let _flush = _stream2.flush();
           
            let mut _reader2= BufReader::new(_stream2.try_clone().unwrap());
            //let mut response = String::new();
            //_reader2.read_line(&mut response).expect("could not read");
            //println!("Server received {}", response);
            
            let _contents2 = body_req_res(_reader2);
            let length = _contents2.len();
            print!("content{}",_contents2);
            let response =
            format!("{status_line}\r\nContent-Length: {length}\r\n\r\n{_contents2}");
            stream.write_all(response.as_bytes()).unwrap();
            
    } else {
            println!("Couldn't connect to server...");
    }
        
    
}

fn body_req_res(mut reader : BufReader<TcpStream>) -> String{
   
    let mut name = String::new();
    loop {
        let r = reader.read_line(&mut name).unwrap();
        if r < 3 { //detect empty line
            break;
        }
    }
    let mut size = 0;
    let linesplit = name.split("\n");
    for l in linesplit {
        if l.starts_with("Content-Length") {
            let sizeplit = l.split(":");
            for s in sizeplit {
                if !(s.starts_with("Content-Length")) {
                   size = s.trim().parse::<usize>().unwrap(); //Get Content-Length
                }
            }
        }
    }
    let mut buffer = vec![0; size]; //New Vector with size of Content  
    reader.read_exact(&mut buffer).unwrap(); //Get the Body Content.
    let body = std::str::from_utf8(&buffer).unwrap();
     
   body.to_string()
}


fn body_request(input: String) -> String{
    
    
    let request = Builder::new()
    .method("POST")
    .uri("http://localhost:8000")
    .header("User-Agent", "rust")
    .header("Accept", "*/*")
    .header("Content-Length", input.len().to_string())
    .version(Version::HTTP_11)
    .body(input)
    .unwrap();

let (parts, body) = request.into_parts();

let mut request_str = format!("{} / HTTP/1.1\nHost: {}\r\n", parts.method, parts.uri);

for (name, value) in parts.headers.iter() {
    request_str.push_str(&format!("{}: {}\r\n", name.as_str(), value.to_str().unwrap()));
}
request_str.push_str("\r\n");
request_str.push_str(&body);
      
  request_str
}