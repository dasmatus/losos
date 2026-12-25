//! The settings an `overrides.nix` body amounts to.

use super::value::Raw;
use super::Overrides;
use crate::model::{Settings, Switch};
use alloc::string::{String, ToString};

impl Overrides<'_> {
    /// The body as [`Settings`]. A missing key keeps its default, so a
    /// partial file, or one from before an option existed, still reads.
    /// `edgeGateway.tunnel.enable` also reads its two older spellings,
    /// `proxy.enable` and `cfd.enable`, when the current one is absent.
    #[must_use]
    pub fn settings(self) -> Settings {
        let base = Settings::default();
        let tunnel = self
            .lookup("edgeGateway.tunnel.enable")
            .or_else(|| self.lookup("proxy.enable"))
            .or_else(|| self.lookup("cfd.enable"));
        Settings::build()
            .sharing_my_storage(self.switch(base.sharing_my_storage(), "sharingMyStorage"))
            .sharing_locally(self.switch(base.sharing_locally(), "sharingLocally"))
            .host_name(self.text(base.host_name().clone(), "hostName"))
            .gpu_enable(self.switch(base.gpu_enable(), "gpu.enable"))
            .proxy_enable(base.proxy_enable().parsed(tunnel.as_deref()))
            .cluster_enable(self.switch(base.cluster_enable(), "cluster.enable"))
            .share_compute(self.switch(base.share_compute(), "cluster.shareCompute"))
            .lend_enable(self.switch(base.lend_enable(), "inference.lend.enable"))
            .compute_window_start(self.text(
                base.compute_window_start().clone(),
                "cluster.computeWindow.start",
            ))
            .compute_window_end(self.text(
                base.compute_window_end().clone(),
                "cluster.computeWindow.end",
            ))
            .hardening_malloc(self.switch(base.hardening_malloc(), "hardening.malloc"))
            .hardening_nosmt(self.switch(base.hardening_nosmt(), "hardening.nosmt"))
            .hardening_usbguard(self.switch(base.hardening_usbguard(), "hardening.usbguard"))
            .done()
    }

    fn switch(self, base: Switch, key: &str) -> Switch {
        base.parsed(self.lookup(key).as_deref())
    }

    fn text(self, base: String, key: &str) -> String {
        self.lookup(key)
            .map_or(base, |raw| Raw::new(&raw).unquoted().to_string())
    }
}

impl Switch {
    /// `true` or `false`; anything else, a missing key too, keeps `self`.
    fn parsed(self, raw: Option<&str>) -> Self {
        match raw {
            Some("true") => Switch::On,
            Some("false") => Switch::Off,
            _ => self,
        }
    }
}
