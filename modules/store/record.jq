# One store record, checked before it may become a unit (modules/quadlets.nix,
# losos-store-sync). The record is data written by lososd, never trusted:
# this returns a normalised object, and everything else in the record is
# dropped. None of the fields that could ask for root, a capability, a
# device, a host path or a cluster token is copied into the output.
#
# The account (`runAs`) must be one of the three, the owner's for an MCP,
# and open on this box now ($accounts, from the built system).
def refok:
  split("/") as $parts | $parts[0] as $host
  | (test("^[a-z0-9][a-z0-9._/-]{0,200}(:[A-Za-z0-9._-]{1,64})?(@sha256:[0-9a-f]{64})?$")
     and (contains("//") | not) and (contains("..") | not)
     and (if (($parts | length) > 1) and ($host | test("[.:]"))
          then ($registries | index($host)) != null else true end));
def npmeok: test("^(@[a-z0-9][a-z0-9._-]*/)?[a-z0-9][a-z0-9._-]*(@[A-Za-z0-9._+-]+)?$");
def pipeok: test("^[A-Za-z0-9][A-Za-z0-9._-]*(==[A-Za-z0-9._+!-]+)?$");
def cargook: test("^[a-z0-9][a-z0-9_-]{0,63}(@[A-Za-z0-9._+-]+)?$");
(if type == "object"
 then . + { source: (.runtime // .source), installRef: (.package // .installRef) }
 else . end) as $r
| $r
| if ($r | type) != "object" then error("not an object") else . end
| if ($r.id | type) != "string" or ($r.id | test("^[a-z0-9][a-z0-9_-]{0,47}$") | not) or $r.id != $id
  then error("bad id") else . end
| if any($r | keys[]; test("^(privileged|cap_add|capAdd|cap_drop|devices|device|pid|ipc|network_mode|networkMode|volumes|volume|binds|tmpfs|user|uid|gid|userns|userns_mode|security_opt|securityOpt|cgroup|restart_policy|secrets|env_file|podman_args|PodmanArgs|entrypoint)$"))
  then error("the record asks for a privilege or a mount of its own") else . end
| if ($r.kind | IN("mcp", "service") | not) then error("bad kind") else . end
| if ($r.name | type) != "string" or ($r.name | length) == 0 or ($r.name | length) > 80
     or ($r.name | explode | any(. < 32 or . == 127 or . == 34 or . == 92))
  then error("bad name") else . end
| if ($r.target | IN("assistant", "box") | not) then error("bad target") else . end
| ($r.runAs // "notshared") as $runAs
| if ($runAs | type) != "string" or ($runAs | IN("notshared", "shared", "kindashared") | not)
  then error("runAs is not notshared, shared or kindashared") else . end
| if $r.kind == "mcp" and $runAs != "notshared" then error("an MCP runs as notshared") else . end
| if ($accounts | index($runAs)) == null
  then error("runAs \($runAs) is not open on this box now") else . end
| if ($r.source | IN("npm", "pip", "cargo", "oci", "dockerhub") | not) then error("bad source") else . end
| if ($r.kind == "mcp" and ($r.source | IN("npm", "pip", "cargo", "oci") | not))
  or ($r.kind == "service" and ($r.source | IN("dockerhub", "oci") | not))
  then error("source does not match kind") else . end
| if ($r.installRef | type) != "string" then error("bad installRef") else . end
| if (($r.source == "oci" or $r.source == "dockerhub") and ($r.installRef | refok | not))
  then error("installRef is not an allowlisted OCI ref") else . end
| if ($r.source == "npm" and ($r.installRef | npmeok | not))
  then error("installRef is not an npm package") else . end
| if ($r.source == "pip" and ($r.installRef | pipeok | not))
  then error("installRef is not a pip package") else . end
| if ($r.source == "cargo" and ($r.installRef | cargook | not))
  then error("installRef is not a cargo crate") else . end
| if ($r.assistantSlug != null and (
      ($r.assistantSlug | type) != "string"
      or ($r.assistantSlug | test("^[a-z0-9][a-z0-9-]{0,39}$") | not)))
  then error("bad assistantSlug") else . end
| ($r.values // {}) as $v
| if ($v | type) != "object" then error("values must be an object") else . end
| if any($v | keys[];
         (test("^[A-Za-z_][A-Za-z0-9_]*$") | not)
         or test("(KUBECONFIG|KUBE_|CREDENTIAL|SERVICE_ACCOUNT|SA_TOKEN|RANCHER|DOCKER_CONFIG|SSH_AUTH|GPG_)"))
  then error("a value names a cluster credential or is not an env name") else . end
| if any($v | to_entries[] | select(.key | IN("transport", "command", "port", "frontPort") | not);
         (.value | type | IN("string", "number", "boolean") | not)
         or ((.value | tostring | length) > 4096)
         or (.value | tostring | test("\\n|\\r|\\t"))
         or (.value | tostring | contains("\""))
         or (.value | tostring | contains("\\")))
  then error("values must be short single-line scalars") else . end
| ($v.transport // $r.transport // (if $v.port then "http" else "stdio" end)) as $transport
| if ($transport | IN("stdio", "http") | not) then error("bad transport") else . end
| if ($v.port != null and ($v.port | type) != "number")
  or ($v.frontPort != null and ($v.frontPort | type) != "number")
  then error("ports must be numbers") else . end
| if ($r.kind == "mcp" and $transport == "http" and $v.port != null
       and ($v.port < $mcpFrom or $v.port > $mcpTo))
  then error("MCP port is outside losos.store.mcpPorts") else . end
| if ($r.kind == "service" and $v.frontPort != null
       and ($v.frontPort < $appsFrom or $v.frontPort > $appsTo))
  then error("service port is outside losos.apps.ports") else . end
| ($v.command // $r.command // []) as $cmd
| if ($cmd | type) != "array"
  or any($cmd[]; (type != "string") or (test("^[A-Za-z0-9_./@:=%+,-]{1,256}$") | not))
  then error("command must be simple shell words") else . end
| if any($cmd[]; test("(?i)(token=|password=|passwd=|secret=|api_key=|apikey=|--token|--password|--api-key|bearer_|private_key=)"))
  then error("a command carries a secret; put it in values, which is loaded as a credential") else . end
| {
    id: $r.id,
    kind: $r.kind,
    name: ($r.name | .[0:64]),
    source: $r.source,
    installRef: $r.installRef,
    target: $r.target,
    runAs: $runAs,
    assistantSlug: $r.assistantSlug,
    transport: $transport,
    command: $cmd,
    port: $v.port,
    frontPort: $v.frontPort,
    image: (if $r.source == "npm" then $npm
            elif $r.source == "pip" then $pip
            elif $r.source == "cargo" then $cargo
            else $r.installRef end),
    env: ($v | del(.transport, .command, .port, .frontPort)),
    # It runs from a Compose file an administrator wrote.
    own: ($r.kind == "service" and ($r.compose | type) == "object"),
  }
