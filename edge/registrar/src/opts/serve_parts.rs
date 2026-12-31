//! The optional services of `serve`, each off unless its first flag is
//! given: inference, the gateway, Tor and I2P, the exit, Tang, the
//! operator's access and the manage page.

use miette::{miette, Result};

use super::{arg, parse_range, req, ManageOpts, ServeOpts};

impl ServeOpts {
    pub(super) fn read_inference(
        rest: &[String],
    ) -> Result<Option<crate::inference::InferenceOpts>> {
        Ok(match arg(rest, "--inference-models") {
            None => None,
            Some(file) => Some(
                crate::inference::InferenceOpts::build()
                    .models_file(file.to_string())
                    .port_range(parse_range(arg(rest, "--llm-port-range").ok_or_else(
                        || miette!("--inference-models needs --llm-port-range"),
                    )?)?)
                    .env_dir(
                        arg(rest, "--llm-env-dir")
                            .unwrap_or("/run/losos-llm-env")
                            .to_string(),
                    )
                    .socket_dir(
                        arg(rest, "--llm-socket-dir")
                            .unwrap_or("/run/losos-llm-heads")
                            .to_string(),
                    )
                    .done(),
            ),
        })
    }

    pub(super) fn read_gateway(rest: &[String]) -> Option<crate::gateway::GatewayOpts> {
        arg(rest, "--gateway-key-file").map(|key| {
            crate::gateway::GatewayOpts::build()
                .key_file(key.to_string())
                .settings_file(
                    arg(rest, "--gateway-settings-file")
                        .unwrap_or("/var/lib/losos-gateway/settings.json")
                        .to_string(),
                )
                .measured_file(
                    arg(rest, "--gateway-measured-file")
                        .unwrap_or("/run/losos-gateway/settings.json")
                        .to_string(),
                )
                .tpm_dir(
                    arg(rest, "--gateway-tpm-dir")
                        .unwrap_or("/run/losos-gateway/tpm")
                        .to_string(),
                )
                .tcti(
                    arg(rest, "--gateway-tcti")
                        .unwrap_or("device:/dev/tpm0")
                        .to_string(),
                )
                .front_addr(arg(rest, "--gateway-front-addr").map(str::to_string))
                .done()
        })
    }

    pub(super) fn read_hidden(rest: &[String]) -> Result<Option<crate::hidden::HiddenOpts>> {
        Ok(match arg(rest, "--hidden-dir") {
            None => None,
            Some(dir) => Some(
                crate::hidden::HiddenOpts::build()
                    .dir(dir.to_string())
                    .addresses_file(
                        arg(rest, "--hidden-addresses")
                            .unwrap_or("/var/lib/losos-hidden/addresses.json")
                            .to_string(),
                    )
                    .http_port(
                        arg(rest, "--hidden-http-port")
                            .unwrap_or("8480")
                            .parse()
                            .map_err(|_| miette!("bad --hidden-http-port"))?,
                    )
                    .https_port(
                        arg(rest, "--hidden-https-port")
                            .unwrap_or("8444")
                            .parse()
                            .map_err(|_| miette!("bad --hidden-https-port"))?,
                    )
                    .done(),
            ),
        })
    }

    pub(super) fn read_exit(rest: &[String]) -> Result<Option<crate::exit::ExitOpts>> {
        Ok(match arg(rest, "--exit-dir") {
            None => None,
            Some(dir) => Some(
                crate::exit::ExitOpts::build()
                    .dir(dir.to_string())
                    .subnet(
                        crate::exit::Addresses::parse_subnet(
                            arg(rest, "--exit-subnet").unwrap_or("10.153.0.0/16"),
                        )
                        .ok_or_else(|| miette!("bad --exit-subnet"))?,
                    )
                    .endpoint(req(rest, "--exit-endpoint")?.to_string())
                    .public_key_file(req(rest, "--exit-public-key-file")?.to_string())
                    .onion_file(arg(rest, "--exit-onion-file").map(str::to_string))
                    .onion_port(
                        arg(rest, "--exit-onion-port")
                            .unwrap_or("1080")
                            .parse()
                            .map_err(|_| miette!("bad --exit-onion-port"))?,
                    )
                    .done(),
            ),
        })
    }

    pub(super) fn read_tang(rest: &[String]) -> Option<crate::tang::TangOpts> {
        arg(rest, "--tang-dir").map(|dir| {
            crate::tang::TangOpts::build()
                .dir(dir.into())
                .tangd(arg(rest, "--tangd").unwrap_or("tangd").into())
                .keygen(arg(rest, "--tangd-keygen").unwrap_or("tangd-keygen").into())
                .done()
        })
    }

    pub(super) fn read_operator(rest: &[String]) -> Option<crate::operator::OperatorOpts> {
        arg(rest, "--access-dir").map(|dir| {
            crate::operator::OperatorOpts::build()
                .access_dir(dir.to_string())
                .keys_file(
                    arg(rest, "--access-keys-file")
                        .unwrap_or("/etc/losos/edge-access-keys.asc")
                        .to_string(),
                )
                .seal_script(arg(rest, "--seal-credential").map(str::to_string))
                .systemd_run(arg(rest, "--systemd-run").map(str::to_string))
                .done()
        })
    }

    pub(super) fn read_manage(rest: &[String]) -> Option<ManageOpts> {
        arg(rest, "--manage-key-file").map(|file| {
            ManageOpts::keyed(file.to_string())
                .with_ui_dir(arg(rest, "--manage-ui").map(str::to_string))
                .with_traefik_metrics(arg(rest, "--manage-traefik-metrics").map(str::to_string))
                .with_netboot_marker(arg(rest, "--netboot-marker").map(str::to_string))
                .with_netboot_discover(arg(rest, "--netboot-discover").map(str::to_string))
        })
    }
}
