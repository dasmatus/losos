# Which options a local edge gateway sets on the boxes joined to it
# (backend/edge-core/src/manage.rs). Every option a running box can change is
# managed, so a new one is too; `owner` lists the exceptions and why each
# stays with the box's own administrators. An entry covers the option of that
# name and everything below it. nix/tests/managed-options.nix keeps this list
# and the option tree in step.
{ lib }:

let
  owner = {
    updates = [
      "upgradeFlakeUri"
      "cache"
      "configRepo"
      "autoprovision"
      "installer"
    ];
    secrets = [
      "shared.fscrypt"
      "kindashared.fscrypt"
      "tls"
    ];
    link = [
      "edgeless"
      "edgeGateway"
    ];
    access = [
      "access"
      "admin"
      "backend"
      "identity.enable"
      "identity.port"
      "identity.rqlite"
      "reset"
    ];
    outside = [
      "mail.keyserver"
      "repair"
      "report.api"
      "report.clientId"
      "report.login"
      "report.repository"
      "tag.meshUrl"
      "tag.unslothUrl"
      "tag.url"
    ];
    folders = [
      "office.folder"
      "store.dataDir"
      "store.quadletDir"
      "store.stateDir"
    ];
  };

  # Managed, but each box has its own value: its name, its hardware, and what
  # it can spare.
  perBox = [
    "chat.serverName"
    "cloud.mesh.name"
    "cluster.nodeName"
    "docker.kvm"
    "gpu"
    "hostName"
    "inference.lend.memoryMiB"
    "inference.lend.threads"
    "storage"
    "t3code"
    "vms"
  ];

  covers = name: prefix: name == prefix || lib.hasPrefix "${prefix}." name;
  covered = name: lib.any (covers name);
in
{
  inherit owner perBox;

  # The fields the option's row in the document gets.
  row =
    {
      name,
      editor,
      readOnly,
    }:
    let
      form = editor.form or editor.inner.form or "";
      why = lib.findFirst (reason: covered name owner.${reason}) null (lib.attrNames owner);
      ownerOnly =
        if readOnly then
          "fixed"
        else if form == "path" then
          "secrets"
        else
          why;
    in
    if ownerOnly != null then
      { inherit ownerOnly; }
    else
      { managed = true; } // lib.optionalAttrs (covered name perBox) { perBox = true; };
}
