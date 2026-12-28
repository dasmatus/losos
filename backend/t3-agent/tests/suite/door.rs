//! A stand-in for the edge's door: it knows one box and copies bytes.

use std::io::{self, BufRead as _, BufReader, Read as _, Write as _};
use std::net::{Shutdown, SocketAddr, TcpStream};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::thread;

use losos_t3_core::{Answer, Ask, DoorSide, Secret};

pub(crate) struct Door {
    boxes: Arc<Mutex<Vec<TcpStream>>>,
    keys: Arc<Mutex<Vec<String>>>,
}

impl Door {
    pub(crate) fn open(socket: &Path, worker: SocketAddr, secret: Secret) -> Self {
        let listener = UnixListener::bind(socket).unwrap();
        let door = Self {
            boxes: Arc::default(),
            keys: Arc::default(),
        };
        let (boxes, keys) = (Arc::clone(&door.boxes), Arc::clone(&door.keys));
        thread::spawn(move || {
            for shim in listener.incoming() {
                let (shim, secret) = (shim.unwrap(), secret.clone());
                let (boxes, keys) = (Arc::clone(&boxes), Arc::clone(&keys));
                thread::spawn(move || Self::serve(shim, worker, secret, &boxes, &keys));
            }
        });
        door
    }

    fn serve(
        shim: UnixStream,
        worker: SocketAddr,
        secret: Secret,
        boxes: &Mutex<Vec<TcpStream>>,
        keys: &Mutex<Vec<String>>,
    ) {
        let mut line = Vec::new();
        let mut from_shim = BufReader::new(shim.try_clone().unwrap());
        from_shim.read_until(b'\n', &mut line).unwrap();
        let ask = Ask::read(&line).unwrap();
        keys.lock().unwrap().push(ask.key().into());
        let mut to_shim = shim;
        let Ok(to_worker) = Self::dial(worker, secret) else {
            let answer = Answer::Error("no box answers".into());
            to_shim.write_all(answer.line().as_bytes()).unwrap();
            return;
        };
        let answer = Answer::Box("one".into());
        to_shim.write_all(answer.line().as_bytes()).unwrap();
        boxes.lock().unwrap().push(to_worker.try_clone().unwrap());
        let mut from_worker = to_worker.try_clone().unwrap();
        thread::spawn(move || {
            let _ = io::copy(&mut from_worker, &mut to_shim);
            let _ = to_shim.shutdown(Shutdown::Both);
        });
        let mut to_worker = to_worker;
        let _ = io::copy(&mut from_shim, &mut to_worker);
        let _ = to_worker.shutdown(Shutdown::Both);
    }

    /// Connect to a worker and prove both ends.
    pub(crate) fn dial(worker: SocketAddr, secret: Secret) -> io::Result<TcpStream> {
        let mut stream = TcpStream::connect(worker)?;
        let door = DoorSide::new(secret, [7; 32]);
        stream.write_all(&door.hello())?;
        let mut reply = [0; 64];
        stream.read_exact(&mut reply)?;
        let answer = door.answer(&reply).map_err(io::Error::other)?;
        stream.write_all(&answer)?;
        Ok(stream)
    }

    /// Cut every connection to a box.
    pub(crate) fn cut(&self) {
        for stream in self.boxes.lock().unwrap().drain(..) {
            let _ = stream.shutdown(Shutdown::Both);
        }
    }

    pub(crate) fn keys(&self) -> Vec<String> {
        self.keys.lock().unwrap().clone()
    }
}
