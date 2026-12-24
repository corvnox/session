// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_input::MAX_PASTE_BYTES;
use corvnox_platform::{
    ExitInfo, PtyBackend, PtyError, PtyHandle, PtySize, ReadOutcome, SpawnSpec, WriteOutcome,
};
use corvnox_session::{MAX_PENDING_INPUT_BYTES, SessionError, SessionHost};

struct BlockedBackend;

impl PtyBackend for BlockedBackend {
    fn spawn(&self, _spec: &SpawnSpec) -> Result<Box<dyn PtyHandle>, PtyError> {
        Ok(Box::new(BlockedHandle))
    }
}

struct BlockedHandle;

impl PtyHandle for BlockedHandle {
    fn read(&mut self, _buf: &mut [u8]) -> Result<ReadOutcome, PtyError> {
        Ok(ReadOutcome::Eof)
    }

    fn write(&mut self, _bytes: &[u8]) -> Result<WriteOutcome, PtyError> {
        Ok(WriteOutcome::WouldBlock)
    }

    fn resize(&mut self, _size: PtySize) -> Result<(), PtyError> {
        Ok(())
    }

    fn try_wait(&mut self) -> Result<Option<ExitInfo>, PtyError> {
        Ok(None)
    }

    fn wait(&mut self) -> Result<ExitInfo, PtyError> {
        Err(PtyError::Closed)
    }

    fn kill(&mut self) -> Result<(), PtyError> {
        Ok(())
    }
}

#[test]
fn blocked_pty_backpressures_pending_input() {
    let mut host = SessionHost::spawn(&BlockedBackend, SpawnSpec::new("blocked")).expect("host");
    let pane = host.pane_mut();
    let chunk = "x".repeat(MAX_PASTE_BYTES);
    for _ in 0..(MAX_PENDING_INPUT_BYTES / MAX_PASTE_BYTES) {
        pane.send_paste(&chunk).expect("within pending limit");
    }
    assert_eq!(pane.pending_input_len(), MAX_PENDING_INPUT_BYTES);

    let error = pane.send_paste("!").expect_err("limit must reject input");
    assert!(matches!(
        error,
        SessionError::InputBackpressure { limit } if limit == MAX_PENDING_INPUT_BYTES
    ));
    assert_eq!(pane.pending_input_len(), MAX_PENDING_INPUT_BYTES);

    let report = pane.pump().expect("pump");
    assert!(report.eof);
    assert_eq!(report.input_bytes_written, 0);
    assert_eq!(pane.pending_input_len(), MAX_PENDING_INPUT_BYTES);
}
