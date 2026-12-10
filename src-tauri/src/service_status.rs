use serde::{Deserialize, Serialize};
use std::{
    io,
    path::{Path, PathBuf},
    time::Duration,
};
use tokio::{
    io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader},
    net::UnixStream,
};

use crate::integrations::application_data_dir;

pub(crate) const STATUS_REQUEST: &str = "service_status";

#[derive(Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub(crate) enum BrokerReply {
    ServiceStatus {
        terminal_helper: Option<PathBuf>,
        accessibility: bool,
    },
}

pub(crate) fn query(home: &Path) -> io::Result<BrokerReply> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let socket = application_data_dir(home).join("broker.sock");
    runtime.block_on(async {
        tokio::time::timeout(Duration::from_secs(2), async {
            let mut stream = UnixStream::connect(socket).await?;
            stream
                .write_all(format!("{{\"kind\":\"{STATUS_REQUEST}\"}}\n").as_bytes())
                .await?;
            let mut reply = Vec::new();
            BufReader::new(stream.take(16 * 1024))
                .read_until(b'\n', &mut reply)
                .await?;
            if !reply.ends_with(b"\n") {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "Incomplete service response",
                ));
            }
            serde_json::from_slice(&reply)
                .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
        })
        .await
        .map_err(|_| io::Error::new(io::ErrorKind::TimedOut, "Service request timed out"))?
    })
}

pub(crate) fn connection_refused(socket: &Path) -> bool {
    let Ok(runtime) = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    else {
        return false;
    };
    matches!(runtime.block_on(async {
        tokio::time::timeout(Duration::from_millis(250), UnixStream::connect(socket)).await
    }), Ok(Err(error)) if error.kind() == io::ErrorKind::ConnectionRefused)
}
