# One service of a shaped Compose project as a .container file: the jq
# filter the installed apps and the store's services share.
{ pkgs }:

# The shaped project is a small subset (backend/src/compose.rs): host
# network, a keep-id user namespace, no capabilities, folder and volume
# mounts, labels for Traefik — each key has one quadlet answer, and
# `depends_on` becomes the [Unit] ordering.
#
# Root installs the file, so its text is the app's only up to the end
# of each value. The shaping refuses control characters
# (backend/src/compose/unit_text.rs); this filter checks again:
#   * the image and the platform must be what they say (the platform
#     goes on PodmanArgs=, which Podman splits into flags of its own);
#   * a command's words, the environment and the labels are written as
#     quoted words, escaped the way quadlet reads them (a line break as
#     `\n`, a quote as `\"`) and the way systemd reads the ExecStart=
#     quadlet makes (`%%`, `$$`), so a quote cannot start a second word;
#   * and no line of the result may hold a control character at all.
# An `entrypoint` list's first word is the entrypoint, the rest go
# before the arguments, as Podman would run them.
pkgs.writeText "losos-app-quadlet.jq" ''
  def volstr:
    if .type == "tmpfs" then "Tmpfs=\(.target)"
    elif (.source // "") == "" then "Volume=\(.target)"
    else "Volume=\(.source):\(.target)\(if (.read_only // false) == true then ":ro" else "" end)" end;
  def word:
    "\"" + (tostring
      | gsub("\\\\"; "\\\\") | gsub("\""; "\\\"")
      | gsub("\n"; "\\n") | gsub("\t"; "\\t")
      | gsub("%"; "%%") | gsub("\\$"; "$$")) + "\"";
  def words: map(word) | join(" ");
  def name: test("^[A-Za-z0-9][A-Za-z0-9_.-]{0,62}$");
  . as $s
  | if (($s.image | type) != "string") or ($s.image | test("^[A-Za-z0-9][A-Za-z0-9._/:@-]{0,511}$") | not)
    then error("the image is not an image reference") else . end
  | if $s.platform != null and ((($s.platform | type) != "string") or ($s.platform | test("^[a-z0-9_]+/[a-z0-9_]+(/[a-z0-9_]+)?$") | not))
    then error("the platform is not os/arch") else . end
  | (if ($s.entrypoint | type) == "array" then $s.entrypoint else [] end) as $ep
  | (if ($s.command | type) == "array" then $s.command else [] end) as $cmd
  | (if ($s.command | type) == "string" then $s.command else "" end) as $line
  | (
    [ "[Container]"
    , "Image=\($s.image)"
    , "ContainerName=\($appPrefix)-\($release)-\($name)"
    , "Network=host"
    , "UserNS=keep-id"
    ]
    + (if ($s.user // "") != "" then [ "User=\($s.user)" ] else [] end)
    # The shaped service already carries `security_opt` and `cap_drop`;
    # state them on the unit too, so the hardening is visible to anyone
    # reading the .container file (and to the store's own records, which
    # never get to set those fields themselves).
    + (if (($s.security_opt // []) | if type == "array" then index("no-new-privileges") != null else false end) then [ "NoNewPrivileges=true" ] else [] end)
    + (if (($s.cap_drop // []) | if type == "array" then index("ALL") != null else false end) then [ "DropCapability=all" ] else [] end)
    + (if ($ep | length) > 0 then [ "Entrypoint=\($ep[0] | tostring)" ]
       elif ($s.entrypoint | type) == "string" and $s.entrypoint != "" then [ "Entrypoint=\($s.entrypoint)" ]
       else [] end)
    # The entrypoint's other words, then the command: an array as quoted
    # words, a string as the line it is.
    + ([ (($ep[1:] + $cmd) | select(length > 0) | words), $line | select(. != "") ]
       | if length > 0 then [ "Exec=\(join(" "))" ] else [] end)
    + (if $s.working_dir then [ "WorkingDir=\($s.working_dir)" ] else [] end)
    + (if ($s.read_only // false) == true then [ "ReadOnly=true" ] else [] end)
    + (if ($s.init // false) == true then [ "RunInit=true" ] else [] end)
    + (if $s.stop_signal then [ "StopSignal=\($s.stop_signal)" ] else [] end)
    + (if $s.stop_grace_period then [ "StopTimeout=\($s.stop_grace_period)" ] else [] end)
    + (if $s.shm_size then [ "ShmSize=\($s.shm_size)" ] else [] end)
    + (if $s.platform then [ "PodmanArgs=--platform \($s.platform)" ] else [] end)
    + (if $s.pull_policy then [ "Pull=\($s.pull_policy)" ] else [] end)
    + (if ($s.stdin_open // false) == true then [ "PodmanArgs=-i" ] else [] end)
    + (if ($s.tty // false) == true then [ "PodmanArgs=-t" ] else [] end)
    + [ ($s.extra_hosts // [] | (if type == "object" then to_entries[] else .[] end) | "AddHost=\(.)") ]
    + [ ($s.environment // {} | to_entries[] | "Environment=\("\(.key)=\(.value | tostring)" | word)") ]
    + [ ($s.env_file // [] | .[] | "EnvironmentFile=\(.)") ]
    + [ ($s.labels // {} | to_entries[] | "Label=\("\(.key)=\(.value | tostring)" | word)") ]
    + [ ($s.volumes // [] | .[] | volstr) ]
    + (if $s.healthcheck then
          [ "HealthCmd=\(
              if ($s.healthcheck.test | type) == "array"
              then
                ($s.healthcheck.test
                  | if (.[0] == "CMD-SHELL" or .[0] == "CMD") then .[1:] else . end
                  | map(tostring) | join(" "))
              else $s.healthcheck.test end)"
          ]
          + (if $s.healthcheck.interval then [ "HealthInterval=\($s.healthcheck.interval)" ] else [] end)
          + (if $s.healthcheck.timeout then [ "HealthTimeout=\($s.healthcheck.timeout)" ] else [] end)
          + (if $s.healthcheck.retries then [ "HealthRetries=\($s.healthcheck.retries)" ] else [] end)
          + (if $s.healthcheck.start_period then [ "HealthStartPeriod=\($s.healthcheck.start_period)" ] else [] end)
        else [] end)
    + (if $s.depends_on then
          [ "[Unit]"
          , ([ $s.depends_on
               | (if type == "object" then keys[] elif type == "array" then .[] else empty end)
               | if (type == "string") and name then . else error("depends_on names something that is not a service") end
               | "losos-app-\($release)-\(.).service" ] as $deps
             | "After=\($deps | join(" "))"
             , "Requires=\($deps | join(" "))")
          ]
        else [] end)
  )
  | if any(.[]; test("[[:cntrl:]]")) then error("a control character in the unit's text") else . end
  | join("\n")
''
