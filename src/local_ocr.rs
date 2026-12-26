//! Lazy, isolated English fallback. No temp files or window on the desktop.
use crate::Result;
use std::{
    io::{BufRead, BufReader, Write},
    os::windows::process::CommandExt,
    process::{Child, Command, Stdio},
    sync::mpsc::{sync_channel, Receiver, SyncSender},
    time::{Duration, Instant},
};

pub type Word = (i32, i32, i32, i32, String);
pub type Lines = Vec<Vec<Word>>;

struct Worker {
    child: Child,
    tx: SyncSender<Vec<u8>>,
    rx: Receiver<Lines>,
}

impl Worker {
    fn start() -> Result<Self> {
        let runtime = std::env::current_exe()?.with_file_name("runtime");
        if !runtime.join("ocr_worker.py").is_file() {
            return Err("Local OCR is not installed".into());
        }
        let mut child = Command::new(runtime.join("python.exe"))
            .current_dir(&runtime)
            .args(["-I", "ocr_worker.py"])
            .creation_flags(0x08000000)
            .env("OMP_THREAD_LIMIT", "1")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;
        let mut input = child.stdin.take().ok_or("OCR input")?;
        let mut output = BufReader::new(child.stdout.take().ok_or("OCR output")?);
        let (tx, frames) = sync_channel::<Vec<u8>>(1);
        let (replies, rx) = sync_channel(1);
        // The timeout covers both pipe backpressure and recognition.
        std::thread::spawn(move || {
            while let Ok(frame) = frames.recv() {
                let mut reply = String::new();
                if input.write_all(&frame).is_err() || output.read_line(&mut reply).is_err() {
                    break;
                }
                let Ok(lines) = serde_json::from_str::<Lines>(&reply) else {
                    break;
                };
                if replies.send(lines).is_err() {
                    break;
                }
            }
        });
        Ok(Self { child, tx, rx })
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[derive(Default)]
pub struct Fallback {
    worker: Option<Worker>,
    retry: Option<Instant>,
}

impl Fallback {
    pub fn read(&mut self, pixels: &[u8], width: i32, height: i32) -> Result<Lines> {
        if self.retry.is_some_and(|deadline| Instant::now() < deadline) {
            return Err("Local OCR cooling down".into());
        }
        if !(1..=4096).contains(&width)
            || !(1..=1024).contains(&height)
            || width * height > 2_097_152
            || pixels.len() != (width * height * 4) as usize
        {
            return Err("Unsupported OCR region".into());
        }
        let cold = self.worker.is_none();
        self.retry = Some(Instant::now() + Duration::from_secs(20));
        let worker = match self.worker.take() {
            Some(worker) => worker,
            None => Worker::start()?,
        };
        let mut frame = format!("{width} {height}\n").into_bytes();
        frame.reserve(pixels.len() / 4);
        frame.extend(pixels.as_chunks::<4>().0.iter().map(|p| {
            ((29 * u32::from(p[0]) + 150 * u32::from(p[1]) + 77 * u32::from(p[2])) >> 8) as u8
        }));
        worker.tx.try_send(frame)?;
        let timeout = Duration::from_millis(if cold { 1800 } else { 700 });
        let lines = worker.rx.recv_timeout(timeout)?;
        self.worker = Some(worker);
        self.retry = None;
        Ok(lines)
    }
}
