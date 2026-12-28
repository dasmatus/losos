import type { MessageKey } from "@/lib/i18n";

/* The settings of a Store service: the names its image reads, offered while
 * one is typed, and what the box refuses (modules/store/record.jq), told
 * before it is sent. */

/** A setting the box itself reads, or one of every image. */
enum Shared {
  Port = "port",
  FrontPort = "frontPort",
  Command = "command",
  TimeZone = "TZ",
}

export interface Suggestion {
  name: string;
  about?: MessageKey;
}

export class ServiceValues {
  /** The variables an image documents, by its name without the registry. */
  static #own(image: string): readonly string[] {
    switch (image) {
      case "postgres":
        return ["POSTGRES_PASSWORD", "POSTGRES_USER", "POSTGRES_DB", "POSTGRES_INITDB_ARGS", "POSTGRES_HOST_AUTH_METHOD"];
      case "mariadb":
        return ["MARIADB_ROOT_PASSWORD", "MARIADB_DATABASE", "MARIADB_USER", "MARIADB_PASSWORD", "MARIADB_AUTO_UPGRADE"];
      case "mysql":
        return ["MYSQL_ROOT_PASSWORD", "MYSQL_DATABASE", "MYSQL_USER", "MYSQL_PASSWORD"];
      case "minio/minio":
        return ["MINIO_ROOT_USER", "MINIO_ROOT_PASSWORD"];
      case "grafana/grafana":
        return ["GF_SECURITY_ADMIN_USER", "GF_SECURITY_ADMIN_PASSWORD", "GF_SERVER_ROOT_URL"];
      case "deluan/navidrome":
        return ["ND_LOGLEVEL", "ND_SCANSCHEDULE", "ND_BASEURL", "ND_ENABLESHARING"];
      case "jellyfin/jellyfin":
        return ["JELLYFIN_PublishedServerUrl"];
      default:
        return [];
    }
  }

  static suggestions(installRef: string): Suggestion[] {
    const image = installRef.replace(/^docker\.io\//, "").replace(/^library\//, "").replace(/@.*$/, "").replace(/:[^/]*$/, "");
    const shared = Object.values(Shared).map((name) => ({ name, about: `serviceValues.${name}` as const }));
    return [...ServiceValues.#own(image).map((name) => ({ name })), ...shared];
  }

  /** Why the box would refuse a setting; null when it takes it. */
  static wrong(name: string, value: string): MessageKey | null {
    if (name === "") return null;
    if (!/^[A-Za-z_]\w*$/.test(name)) return "serviceValues.wrong.name";
    if (/KUBECONFIG|KUBE_|CREDENTIAL|SERVICE_ACCOUNT|SA_TOKEN|RANCHER|DOCKER_CONFIG|SSH_AUTH|GPG_/.test(name)) return "serviceValues.wrong.cluster";
    switch (name) {
      case Shared.Port:
      case Shared.FrontPort:
        return /^\d{1,5}$/.test(value) && Number(value) >= 1 && Number(value) <= 65535 ? null : "serviceValues.wrong.port";
      case Shared.Command:
        return ServiceValues.#words(value).every((word) => /^[\w./@:=%+,-]{1,256}$/.test(word)) ? null : "serviceValues.wrong.command";
      default:
        return /["\\]/.test(value) ? "serviceValues.wrong.sign" : null;
    }
  }

  /** As the box reads it: a port is a number and a command a list. */
  static sent(name: string, value: string): unknown {
    if (name === Shared.Port || name === Shared.FrontPort) return Number(value);
    return name === Shared.Command ? ServiceValues.#words(value) : value;
  }

  static #words(value: string): string[] {
    return value.split(/\s+/).filter((word) => word !== "");
  }
}
