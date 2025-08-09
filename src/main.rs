use libc::*;
use std::net::TcpStream;
use std::os::unix::io::{AsRawFd, RawFd};
use std::{io, net};

fn main() -> io::Result<()> {
    // Create a TCP listener using std::net
    let listener = net::TcpListener::bind("127.0.0.1:8080")?;
    listener.set_nonblocking(true)?;

    let listener_fd = listener.as_raw_fd();

    println!("Listening on 127.0.0.1:8080");

    // Create epoll instance
    let epoll_fd = unsafe { epoll_create1(0) };
    if epoll_fd < 0 {
        panic!("epoll_create1 failed");
    }

    // Struct for storing file descriptors
    struct Connection {
        fd: RawFd,
        buffer: [u8;1024],
        client_addr: std::net::SocketAddr,
        stream: Option<TcpStream> // Keeping Stream so it doesnot get dropped
    }

    
    let conn = Box::new(Connection {
        fd: listener_fd,
        buffer: [0u8; 1024],
        client_addr: "0.0.0.0:0".parse().unwrap(), // dummy value
        stream: None
    });

    let listnr_ptr = Box::into_raw(conn) as u64;
    
    // Register the listener with epoll
    let mut event = epoll_event {
        events: (EPOLLIN | EPOLLET) as u32,
        u64: listnr_ptr,
    };

    let ctl_res = unsafe { epoll_ctl(epoll_fd, EPOLL_CTL_ADD, listener_fd, &mut event) };
    if ctl_res < 0 {
        panic!("epoll_ctl (add listener) failed");
    }

    const MAX_EVENTS: usize = 10;
    let mut events: [epoll_event; MAX_EVENTS] = unsafe { std::mem::zeroed() };

    loop {
        // epoll_wait will block until at least one of the registered file descriptors is ready
        // Arguments:
        //   epoll_fd          - the epoll instance FD created earlier
        //   events.as_mut_ptr() - pointer to an array where the kernel will write event data
        //   MAX_EVENTS as i32 - maximum number of events to return in this call
        //   -1                - timeout in milliseconds; -1 means "wait indefinitely"
        // Return value:
        //   nfds = number of ready file descriptors returned (0 if timed out, -1 on error)
        // 
        // - If no client connects to 127.0.0.1:8080 and no registered fd becomes ready,
        //   the kernel keeps your thread blocked inside epoll_wait.
        // - It will only return when something happens — like:
        //   * A new connection on the listening socket (listener_fd)
        //   * Data arriving on a registered client socket
        //   * An error/hang-up event

        println!("Blocking Waiting for the eveing....");

        let nfds = unsafe {
            epoll_wait(
                epoll_fd,
                events.as_mut_ptr(),
                MAX_EVENTS as i32,
                -1,
            )
        };

        println!("received {nfds} event/s");

        if nfds < 0 {
            eprintln!("epoll_wait failed");
            break;
        }

        for i in 0..nfds as usize {
            let event = events[i];
            let conn_ptr = event.u64 as *mut Connection;
            let conn = unsafe { &mut *conn_ptr };

            if event.events & EPOLLERR as u32 != 0 || 
               event.events & EPOLLHUP as u32 != 0 || 
               !(event.events & EPOLLIN as u32 !=0 ) {
                
                unsafe {close(conn.fd)};
                continue;
            }

            if conn.fd == listener_fd {
                // Accept all pending connections
                loop {

                    match listener.accept() {
                        Ok((stream, addr)) => {
                            println!("Accepted connection from {}", addr);

                            stream.set_nonblocking(true).unwrap();
                            let stream_fd = stream.as_raw_fd();

                            let client_fd = Box::new(Connection {
                                fd: stream_fd,
                                buffer: [0u8; 1024],
                                client_addr: addr,
                                stream:Some(stream)
                            });

                            let client_fd_ptr = Box::into_raw(client_fd) as u64;

                            let mut client_event = epoll_event {
                                events: (EPOLLIN | EPOLLET) as u32,
                                u64: client_fd_ptr,
                            };
                            let res = unsafe {
                                epoll_ctl(epoll_fd, EPOLL_CTL_ADD, stream_fd, &mut client_event)
                            };

                            if res < 0 {
                                eprintln!("Failed to register client fd: {}", stream_fd);
                            }
                        }
                         // If the loop needs to run again in order to get more data from
                         // listner socket  and there are no more pending connections in the 
                         // kernel's accept queue this need to block the thread and would wait
                         // indefinitely (if were in non blocking mode), but as in this case 
                         // it non blocking so would block error is returned this isn’t a real 
                         // error — it simply means the thread would have blocked waiting for a 
                         // new connection if the socket were in blocking mode
                        Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                            // No more connections to accept

                            break;
                        }
                        Err(e) => {
                            eprintln!("Accept error: {}", e);
                            break;
                        }
                    }
                }
            } else {
                let mut buf = [0u8; 1024];
                loop {
                    let bytes_read = unsafe {
                        read(conn.fd, buf.as_mut_ptr() as *mut _, buf.len())
                    };
                    if bytes_read > 0 {
                        let n = bytes_read as usize;
                        println!(
                            "Received from {}: {}",
                            conn.client_addr,
                            String::from_utf8_lossy(&buf[..n])
                        );
                        let message = "OK";
                        let response = format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",message.len(),message);
                        unsafe {
                            libc::write(conn.fd, response.as_ptr() as *const _, response.len());
                            epoll_ctl(epoll_fd, EPOLL_CTL_DEL, conn.fd, std::ptr::null_mut());
                            let _ = Box::from_raw(conn_ptr);
                        }
                        break;
                    } else if bytes_read == 0 {
                        println!("Client {} disconnected", conn.client_addr);
                        unsafe {
                            epoll_ctl(epoll_fd, EPOLL_CTL_DEL, conn.fd, std::ptr::null_mut());
                            let _ = Box::from_raw(conn_ptr);
                        }
                        break;
                    } else {
                        let err = io::Error::last_os_error();
                        if err.kind() == io::ErrorKind::WouldBlock {
                            break;
                        } else {
                            eprintln!("Read error on {}: {}", conn.client_addr, err);
                            unsafe {
                                epoll_ctl(epoll_fd, EPOLL_CTL_DEL, conn.fd, std::ptr::null_mut());
                                let _ = Box::from_raw(conn_ptr);
                            }
                            break;
                        }
                    }
                }
            
            }
        }
    }

    Ok(())
}
