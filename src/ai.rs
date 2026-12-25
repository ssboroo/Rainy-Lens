use crate::Result;
use std::{
    io::{BufRead, BufReader, Write},
    path::Path,
    process::{Child, Command, Stdio},
    sync::mpsc::{sync_channel, Receiver},
    time::Duration,
};
pub struct Worker {
    child: Child,
    replies: Receiver<String>,
}
impl Worker {
    pub fn launch(dir: &Path) -> Result<Self> {
        let mut cmd = Command::new(dir.join("ai/python.exe"));
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x08000000);
        }
        let mut child = cmd
            .current_dir(dir.join("ai"))
            .args(["-I", "-u"])
            .arg(dir.join("worker.py"))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;
        let reader = BufReader::new(child.stdout.take().ok_or("worker stdout")?);
        let (send, replies) = sync_channel(1);
        std::thread::spawn(move || {
            for line in reader.lines().map_while(std::result::Result::ok) {
                if send.send(line).is_err() {
                    break;
                }
            }
        });
        Ok(Self { child, replies })
    }
    pub fn translate(&mut self, s: &str) -> Result<Option<String>> {
        if s.len() > 512 || s.chars().any(char::is_control) {
            return Ok(None);
        }
        writeln!(self.child.stdin.as_mut().ok_or("worker stdin")?, "{s}")?;
        match self.replies.recv_timeout(Duration::from_secs(20)) {
            Ok(reply) => Ok((!reply.is_empty() && reply.len() < 2048).then_some(reply)),
            Err(_) => {
                let _ = self.child.kill();
                let _ = self.child.wait();
                Err("AI worker timeout".into())
            }
        }
    }
}
impl Drop for Worker {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
