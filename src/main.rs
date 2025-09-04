use std::net::TcpStream;
use std::sync::{Arc, Mutex};
use std::collections::VecDeque;

use serde::{Serialize};
use tungstenite::stream::MaybeTlsStream;
use tungstenite::{connect, Message, WebSocket};

use std::thread;
use std::time::Duration;

use rand::Rng;

#[derive(Debug, Serialize)]
enum RequestMessages {
    SwapInPoolMsg {
        pool_addr: String,
        x: f64,
        x_address: String,
    },
    SwapMsg {
        x: f64,
        x_address: String,
        y_address: String,
    },
}

fn main() {
    env_logger::init();

    let pool_addresses: Vec<&str> = vec![
        "0x0b1a8679d316480914aa7a712a224c14",
        "0x8c9a7b2cf1b1b7739c7595294645606e",
    ];

    let asset_addresses: Vec<&str> = vec![
        "0x123",
        "0x234",
    ];

    let mut send_json = |resp: RequestMessages, socket: &mut WebSocket<MaybeTlsStream<TcpStream>>| {
        let txt = serde_json::to_string(&resp).unwrap();
        socket.send(Message::Text(txt)).unwrap();
    };

    let order_queue = Arc::new(Mutex::new(VecDeque::<i32>::new()));

    let (mut socket, _) = 
        connect("ws://127.0.0.1:3012/socket")
        .expect("Can't connect");


    
    {
        let q1 = Arc::clone(&order_queue);
        thread::spawn(move || {
            loop {
                thread::sleep(Duration::from_secs(rand::thread_rng().gen_range(0..1) as u64));

                q1.lock().unwrap().push_back(1);
            }
        });
    }
    
    {
        let q2 = Arc::clone(&order_queue);
        thread::spawn(move || {
            loop {
                thread::sleep(Duration::from_secs(rand::thread_rng().gen_range(0..1) as u64));

                q2.lock().unwrap().push_back(2);
            }
        });
    }

    
    loop {
        let job = {
            let mut q = order_queue.lock().unwrap();
            q.pop_front()
        };

        //0 = Swap, 1 = SwapInPool
        match job {
            Some(val) => {
                if (val == 1) {
                    let x_asset_address = rand::thread_rng().gen_range(0..2);

                    let message = RequestMessages::SwapMsg { 
                        x: rand::thread_rng().gen_range(0.0..3000.0), 
                        x_address: asset_addresses[x_asset_address].to_string(), 
                        y_address: asset_addresses[(x_asset_address as i8 - 1).abs() as usize].to_string() 
                    };

                    println!("Send: {:?}", message);

                    send_json(message, &mut socket);
                } else {
                    let pool_address = rand::thread_rng().gen_range(0..2);
                    let x_asset_address = rand::thread_rng().gen_range(0..2);

                    let message = RequestMessages::SwapInPoolMsg { 
                        pool_addr: pool_addresses[pool_address].to_string(), 
                        x: rand::thread_rng().gen_range(0.0..3000.0), 
                         x_address:  asset_addresses[x_asset_address].to_string()
                    };

                     println!("Send: {:?}", message);

                    send_json(message, &mut socket);
                }

                let msg = socket.read().expect("Error reading message");
                println!("Received: {:?}", msg)
            },
            None => thread::sleep(Duration::from_millis(rand::thread_rng().gen_range(0..20)))
        }
    }
    // socket.close(None);
}