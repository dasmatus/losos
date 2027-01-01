//! From a volume's copies to a folder: becoming its writer, serving it as
//! a disk, and mounting that.

use std::collections::BTreeSet;
use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::Context as _;
use losos_volumes_core::ext4::Ext4;
use tokio::net::UnixListener;

use crate::device::{Account, Device};
use crate::mounts::{Active, Mounts};
use crate::nbd::Disk;
use crate::placing::Places;
use crate::record::Record;
use crate::relay::Relay;
use crate::sealing::Key;
use crate::writer::Writer;

impl Mounts {
    /// [`Mounts::attach`], given up when too few copies stay in reach: the
    /// kernel would wait for its disk for ever, and the volume's lock too.
    pub(crate) async fn attach_soon(
        &self,
        account: &Account,
        record: Record,
        writer: &Arc<Writer<Relay>>,
    ) -> anyhow::Result<Active> {
        let mut attaching = std::pin::pin!(self.attach(account, record, writer));
        tokio::select! {
            done = &mut attaching => return done,
            () = writer.stalled() => writer.give_up(),
        }
        attaching.await.context("too few copies stay in reach")
    }

    pub(crate) async fn take_over(
        places: &Places,
        record: &Record,
    ) -> anyhow::Result<Writer<Relay>> {
        let until = Instant::now() + Duration::from_secs(75);
        loop {
            let links = places.links(record).into_iter().map(Arc::new).collect();
            match Writer::open(record.clone(), places.me().name(), links).await {
                Err(error) if Instant::now() < until => {
                    tracing::info!("{}: waiting: {error:#}", record.name());
                    tokio::time::sleep(Duration::from_secs(2)).await;
                }
                opened => return opened,
            }
        }
    }

    /// Serve the volume as a disk, give it a filesystem if it has none,
    /// and mount it.
    async fn attach(
        &self,
        account: &Account,
        record: Record,
        writer: &Arc<Writer<Relay>>,
    ) -> anyhow::Result<Active> {
        let share = self.shares().take(account.name())?;
        let at = self.make_room(record.name())?;
        // From here on the lease is kept, however long the disk takes.
        let tended = writer.clone();
        let tending = tokio::spawn(async move {
            tended.keep(Duration::from_secs(5)).await;
        });
        let first = writer.read(&[0]).await.ok().context("the volume is lost")?;
        let first = first.into_iter().next().unwrap_or_default();
        let key = record.sealed().then(|| Key::of(&record, self.code()));
        let key = key.transpose()?;

        let mut device = {
            let _picking = self.picking().lock().await;
            let socket = self.run().join("disk.sock");
            let _ = std::fs::remove_file(&socket);
            let listener = UnixListener::bind(&socket)?;
            let disk = Disk::new(writer.clone(), record.bytes());
            let name = record.name().clone();
            let serving = tokio::spawn(async move {
                let Ok((wire, _)) = listener.accept().await else {
                    return;
                };
                if let Err(error) = disk.serve(wire).await {
                    tracing::warn!("{name}: the disk ended: {error:#}");
                }
            });
            // With no kernel at the other end the disk would wait for ever.
            let connected = Device::connect(&socket, &record).await;
            connected.inspect_err(|_| serving.abort())?
        };
        let ready = async {
            let formatted = match &key {
                Some(key) => {
                    device.unseal(&record, key).await?;
                    !first.is_empty() && Ext4::is_in(&device.first_block().await?)?
                }
                None => Ext4::is_on(&first)?,
            };
            account.trusts(&record, formatted)?;
            if !formatted {
                device.format(self.run()).await?;
            }
            device.mount(&at, account, &record).await
        };
        if let Err(error) = ready.await {
            device.disconnect().await?;
            return Err(error);
        }
        Ok(Active::build()
            .record(record)
            .writer(writer.clone())
            .account(account.name().clone())
            .users(BTreeSet::new())
            .device(device)
            .tending(tending)
            ._share(share)
            .done())
    }
}
