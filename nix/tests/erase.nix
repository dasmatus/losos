# Backup to a bucket, erase, restore: the whole round trip on one box.
#
# The box is laid out like the real one: a tmpfs root, /persist on its own
# disk, and the persisted directories bind-mounted back by impermanence, so
# the boot-time wipe deletes from the same /persist paths it deletes from on
# hardware. /persist carries ext4's `encrypt` feature, as disko formats it,
# so the shared domain is a real fscrypt policy. The bucket is a MinIO on the
# same machine, under /persist/minio, outside /persist/var, which the wipe
# empties (a bucket somewhere else is the point of the feature).
#
# What is asserted, in order:
#
#   1. a backup through lososd's API reaches the bucket, and the bucket holds
#      ciphertext only: a grep for a sentence from the owner's files finds it
#      on the box (the positive control) and not in MinIO's data;
#   2. a locked fscrypt domain is opened for the copy and locked again, the
#      shared one and kindashared's (the side shared with local gateways),
#      each with its own key;
#   3. an erase can be cancelled during its countdown, and a cancelled one
#      changes nothing;
#   4. an erase that runs to its end restarts the box, and the box comes up
#      empty and unclaimed: files, database rows, the shared folder and the
#      secrets are gone, the disk key and the bucket are not; both shared
#      folders are empty; a marker string written into every kind of place
#      a service keeps state (app data, NT hashes, onion keys, logs, caches,
#      a directory no module names, the settings' git history) is found
#      nowhere on /persist, nor in the raw disk's free blocks, while the
#      kept paths (the account ids, the LUKS slot record, the model
#      weights) are still there;
#   5. a restore with the wrong recovery code is refused in plain words, and
#      with the right one the files, the database rows and both shared
#      folders come back, and the box takes the old recovery code again.
{ pkgs, impermanence }:

let
  lososPkgs = import ../packages.nix { inherit pkgs; };
  lososPersistence =
    (import ../../modules/impermanence.nix {
      config = { };
      inherit (pkgs) lib;
      inherit pkgs;
    }).environment.persistence."/persist";
  persistedDirs = builtins.filter (d: d != "/nix") lososPersistence.directories;
in

pkgs.testers.nixosTest {
  name = "losos-erase";

  nodes.machine =
    { lib, pkgs, ... }:
    {
      imports = [
        impermanence.nixosModules.impermanence
        ../../modules/options.nix
        ../../modules/configuration.nix
        ../../modules/daemon.nix
        ../../modules/fscrypt.nix
        ../../modules/backup.nix
      ];

      environment.persistence."/persist" = {
        inherit (lososPersistence) hideMounts files;
        directories = persistedDirs;
      };

      losos.backend.package = lososPkgs.losos-ctl;
      # Sharing on, so the fscrypt unit opens the domain at boot and the
      # test can write into it; the test locks it again by hand before the
      # backup, which is the case the backup has to handle.
      losos.sharingMyStorage = true;
      # And sharing with the local gateways, so kindashared's domain is a
      # second real policy with a key of its own.
      losos.sharingLocally = true;
      # No TPM in this VM: the keyfile path, a supported configuration.
      losos.tpm.enable = false;
      # There is no k3s and no LosOS Cloud service in this VM, so the
      # restore's stop and start of the apps find nothing to do.
      losos.reset.graceMinutes = 1;
      losos.gpu.enable = false;

      networking.networkmanager.enable = lib.mkForce false;
      losos.mdns.enable = lib.mkForce false;

      services.minio = {
        enable = true;
        # nixpkgs marks MinIO insecure since upstream stopped maintaining the
        # community server. Here it is a fixture on loopback inside a test
        # VM, standing in for whatever bucket the owner uses; nothing ships it.
        package = pkgs.minio.overrideAttrs (old: {
          meta = old.meta // {
            knownVulnerabilities = [ ];
          };
        });
        dataDir = [ "/persist/minio/data" ];
        configDir = "/persist/minio/config";
        rootCredentialsFile = pkgs.writeText "minio-credentials" ''
          MINIO_ROOT_USER=boxbackup
          MINIO_ROOT_PASSWORD=boxbackup-secret-123
        '';
      };

      environment.systemPackages = [
        pkgs.minio-client
        pkgs.jq
        pkgs.fscrypt
        pkgs.sqlite
        pkgs.git
      ];

      virtualisation = {
        memorySize = 2048;
        cores = 2;
        diskSize = 4096;
        fileSystems."/" = lib.mkForce {
          device = "tmpfs";
          fsType = "tmpfs";
          options = [ "mode=755" ];
        };
        fileSystems."/persist" = {
          device = "/dev/vda";
          fsType = "ext4";
          neededForBoot = true;
        };
      };

      # What disko and the installer do on a real box: ext4 with the encrypt
      # feature fscrypt needs, and the directories impermanence binds from.
      boot.initrd.systemd.initrdBin = [ pkgs.e2fsprogs ];
      boot.initrd.systemd.services.losos-test-persist = {
        description = "Give /persist the encrypt feature and seed it";
        wantedBy = [ "initrd.target" ];
        after = [ "dev-vda.device" ];
        requires = [ "dev-vda.device" ];
        # Before the fsck too: tune2fs writing the superblock while fsck
        # reads it leaves a bad checksum and the mount refuses the disk.
        before = [
          "sysroot-persist.mount"
          "systemd-fsck@dev-vda.service"
        ];
        unitConfig.DefaultDependencies = false;
        serviceConfig = {
          Type = "oneshot";
          RemainAfterExit = true;
        };
        script = ''
          # e2fsprogs is the only tool put in this initrd (no blkid, no grep),
          # so tune2fs both probes and reads the features. The test driver
          # hands over a disk that is already ext4, without `encrypt`.
          if ! features=$(tune2fs -l /dev/vda 2>/dev/null); then
            mkfs.ext4 -q -O encrypt /dev/vda
          else
            case "$features" in
              *"Filesystem features:"*" encrypt"*) ;;
              *) tune2fs -O encrypt /dev/vda ;;
            esac
          fi
        '';
      };
      boot.initrd.systemd.services.losos-test-persist-dirs = {
        description = "Seed /persist with the dirs nixos-install would have made";
        wantedBy = [ "initrd.target" ];
        requires = [ "sysroot-persist.mount" ];
        after = [ "sysroot-persist.mount" ];
        before = [ "sysroot-var.mount" ];
        unitConfig.DefaultDependencies = false;
        serviceConfig = {
          Type = "oneshot";
          RemainAfterExit = true;
        };
        script = "mkdir -p /sysroot/persist/var /sysroot/persist/etc/keys";
      };
    };

  testScript = ''
    import json
    import shlex

    NOTE = "the plate of salmon stays in the family"
    SHARED_NOTE = "lent to the mesh, kept in fscrypt"
    KINDA_NOTE = "lent to this network only, kept in its own fscrypt"
    ROW = "a row the database must keep"
    EVENT = "a calendar entry LosOS Cloud must keep"
    TRACE = "a trace of the old owner, 7f3c"

    def token():
        return machine.succeed("systemd-creds decrypt --name=admin-token /etc/credstore.encrypted/admin-token -").strip()

    def api(method, path, body=None, expect=200):
        args = f"-s -o /tmp/api.out -w '%{{http_code}}' -X {method} -H 'Authorization: Bearer {token()}'"
        if body is not None:
            args += f" -H 'Content-Type: application/json' --data-binary {shlex.quote(json.dumps(body))}"
        code = machine.succeed(f"curl {args} http://127.0.0.1:8082{path}").strip()
        out = machine.succeed("cat /tmp/api.out")
        assert code == str(expect), f"{method} {path} answered {code}, expected {expect}: {out}"
        return json.loads(out) if out.strip() else None

    def wait_job(state):
        machine.wait_until_succeeds(
            f"curl -fsS -H 'Authorization: Bearer {token()}' http://127.0.0.1:8082/api/backup "
            f"| jq -e '.job.state == \"{state}\" or .job.state == \"failed\"'",
            timeout=300,
        )
        job = api("GET", "/api/backup")["job"]
        print("job:", job)
        assert job["state"] == state, f"job ended {job['state']}: {job.get('message')}"
        return job

    def policy():
        return machine.succeed(
            "echo /persist/home/shared/data/$(cat /etc/machine-id)/shared"
        ).strip()

    def kinda_policy():
        return machine.succeed(
            "echo /persist/home/kindashared/data/$(cat /etc/machine-id)/kindashared"
        ).strip()

    def set_bucket():
        api("POST", "/api/backup/target", {
            "endpoint": "http://127.0.0.1:9000",
            "bucket": "box-backups",
            "region": "us-east-1",
            "accessKeyId": "boxbackup",
            "secretAccessKey": "boxbackup-secret-123",
        })

    machine.start()
    machine.wait_for_unit("multi-user.target")
    machine.wait_for_unit("minio.service")
    machine.wait_for_open_port(9000)
    machine.wait_until_succeeds("curl -fsS 127.0.0.1:8082/api/health")
    machine.wait_until_succeeds("test -s /etc/credstore.encrypted/admin-token")

    with subtest("the box holds an owner's data"):
        machine.succeed(
            "mc alias set local http://127.0.0.1:9000 boxbackup boxbackup-secret-123",
            "mc mb local/box-backups",
            "install -d /var/lib/losos-cloud/notshared/files",
            f"echo '{NOTE}' > /var/lib/losos-cloud/notshared/files/note.txt",
            f"sqlite3 /var/lib/losos-cloud/cloud.db \"create table events (body text); insert into events values ('{EVENT}');\"",
            "install -d /var/lib/losos-repos",
            f"sqlite3 /var/lib/losos-repos/git.db \"create table notes (body text); insert into notes values ('{ROW}');\"",
        )
        machine.wait_for_unit("losos-fscrypt-shared.service")
        p = policy()
        machine.succeed(f"fscrypt status {p} | grep -c '^Unlocked: *Yes'")
        machine.succeed(f"echo '{SHARED_NOTE}' > {p}/lent.txt")
        # Lock it, as it is whenever sharing is off.
        machine.succeed(f"fscrypt lock {p} --quiet")
        machine.succeed(f"fscrypt status {p} | grep -c '^Unlocked: *No'")
        machine.fail(f"cat {p}/lent.txt")
        # kindashared's domain, opened at boot by its own unit and locked by
        # hand the same way. Its key is not the shared one.
        machine.wait_for_unit("losos-fscrypt-kindashared.service")
        k = kinda_policy()
        machine.succeed(f"fscrypt status {k} | grep -c '^Unlocked: *Yes'")
        machine.succeed(f"echo '{KINDA_NOTE}' > {k}/local.txt")
        machine.succeed(f"fscrypt lock {k} --quiet")
        machine.succeed(f"fscrypt status {k} | grep -c '^Unlocked: *No'")
        machine.fail(f"cat {k}/local.txt")
        machine.succeed(
            "test -s /var/secrets/losos-shared-key",
            "test -s /var/secrets/losos-kindashared-key",
            "! cmp -s /var/secrets/losos-shared-key /var/secrets/losos-kindashared-key",
        )

    with subtest("the bucket's secret never comes back"):
        set_bucket()
        view = api("GET", "/api/backup")
        assert view["target"]["hasSecret"] is True, view
        assert "boxbackup-secret-123" not in json.dumps(view)
        # Sealed in the credential store, and nowhere in plaintext.
        machine.succeed("test \"$(stat -c %a /etc/credstore.encrypted/backup-bucket)\" = 600")
        machine.fail("test -e /var/secrets/losos-backup.env")
        machine.fail("grep -rqF boxbackup-secret-123 /var/secrets /etc/credstore.encrypted /persist")
        api("POST", "/api/backup/target", {
            "endpoint": "http://8.8.8.8:9000", "bucket": "box-backups", "accessKeyId": "boxbackup",
        }, expect=400)

    old_code = api("GET", "/api/recovery")["code"]

    with subtest("a backup reaches the bucket as ciphertext"):
        api("POST", "/api/backup/run")
        wait_job("done")
        last = api("GET", "/api/backup")["last"]
        assert last and len(last["snapshot"]) == 64, last
        # The locked domain was opened for the copy and locked again.
        machine.succeed(f"fscrypt status {policy()} | grep -c '^Unlocked: *No'")
        machine.succeed(f"fscrypt status {kinda_policy()} | grep -c '^Unlocked: *No'")
        out = machine.succeed("cat /var/lib/losos-backup/job.log")
        assert "opened the shared folder for the copy" in out, out
        assert "opened the kindashared folder for the copy" in out, out
        # Positive control first, so a grep that cannot read proves nothing.
        machine.succeed(f"grep -rqF '{NOTE}' /var/lib/losos-cloud")
        machine.succeed(f"grep -rqaF '{EVENT}' /var/lib/losos-cloud")
        machine.fail(f"grep -rqaF '{NOTE}' /persist/minio")
        machine.fail(f"grep -rqaF '{SHARED_NOTE}' /persist/minio")
        machine.fail(f"grep -rqaF '{KINDA_NOTE}' /persist/minio")
        machine.fail(f"grep -rqaF '{ROW}' /persist/minio")
        machine.fail(f"grep -rqaF '{EVENT}' /persist/minio")
        machine.fail("test -e /var/lib/losos-backup/stage")

    with subtest("an erase can be cancelled during its countdown"):
        out = api("POST", "/api/erase", {"backup": False})
        assert out["erase"]["phase"] == "waiting" and out["erase"]["cancellable"], out
        api("POST", "/api/backup/run", expect=409)
        api("POST", "/api/erase/cancel")
        assert api("GET", "/api/backup")["erase"] is None
        machine.sleep(70)
        machine.succeed("test -e /var/lib/losos-cloud/notshared/files/note.txt")

    with subtest("the owner leaves traces in every corner of /persist"):
        traces = [
            "/var/lib/losos-podman/notshared/apps/app.json",
            "/var/lib/losos-windows/smbpasswd",
            "/var/lib/losos-office/draft.paperx",
            "/var/lib/losos-mail/state",
            "/var/lib/tor/onion/box/hs_ed25519_secret_key",
            "/var/lib/i2pd/destinations/box.dat",
            "/var/lib/a-module-added-later/state",
            "/var/lib/private/ollama/id_ed25519",
            "/var/lib/systemd/coredump/core.lososd",
            "/var/log/nginx/access.log",
            "/var/cache/losos-mail/thumb",
            "/var/.hidden-state",
        ]
        for path in traces:
            machine.succeed(f"install -D -m 0600 /dev/null {path}", f"echo '{TRACE}' > {path}")
        machine.succeed(
            "install -D -m 0644 /dev/null /var/lib/private/ollama/models/blobs/sha256-weights",
            "echo 'published weights' > /var/lib/private/ollama/models/blobs/sha256-weights",
            "install -D -m 0600 /dev/null /var/lib/losos-unlock/slot",
            "echo 1 > /var/lib/losos-unlock/slot",
            "install -D -m 0600 /dev/null /var/lib/nixos/kept-by-the-wipe",
            "install -D -m 0600 /dev/null /var/lib/userborn/kept-by-the-wipe",
        )
        # The settings as the installer leaves them, then a change the owner
        # made and took back: only the history still holds it.
        git = "git -C /etc/nixos -c user.email=t@t -c user.name=t"
        machine.succeed(
            "install -D -m 0644 /dev/null /etc/nixos/modules/overrides.nix",
            f"{git} init -q",
            f"echo '{{ ... }}: {{ }} # {TRACE}' > /etc/nixos/modules/overrides.nix",
            f"{git} add -A && {git} commit -qm 'a setting of the owner'",
            "echo '{ ... }: { }' > /etc/nixos/modules/overrides.nix",
            f"{git} commit -qam 'taken back'",
        )
        # Positive control: grep finds the marker where it was put.
        found = machine.succeed(f"{{ grep -rlaF '{TRACE}' /persist 2>/dev/null || true; }} | sort").split()
        assert len(found) >= len(traces), found
        machine.succeed(f"{git} log -p | grep -F '{TRACE}' >/dev/null")
        machine.succeed("sync", f"grep -qaF '{TRACE}' /dev/vda")

    old_token = token()

    with subtest("an erase that runs out restarts into the wipe"):
        api("POST", "/api/erase", {"backup": True})
        machine.wait_for_shutdown()

    machine.start()
    machine.wait_for_unit("multi-user.target")
    machine.wait_until_succeeds("curl -fsS 127.0.0.1:8082/api/health")
    machine.wait_until_succeeds("test -s /etc/credstore.encrypted/admin-token")

    with subtest("the box comes back empty and unowned"):
        machine.succeed("journalctl -b -u losos-factory-wipe | grep -c 'deleting the owner'")
        machine.fail("test -e /persist/.losos-factory-wipe")
        machine.fail("test -e /var/lib/losos-cloud/notshared/files/note.txt")
        machine.fail("test -e /etc/credstore.encrypted/backup-bucket")
        assert token() != old_token, "the admin token survived the erase"
        claim = machine.succeed("curl -fsS 127.0.0.1:8082/api/setup/claim")
        assert '"claimed":false' in claim.replace(" ", ""), claim
        machine.fail("test -e /var/lib/losos-repos/git.db")
        machine.fail("test -e /var/lib/losos-cloud/cloud.db")
        machine.wait_for_unit("losos-fscrypt-shared.service")
        machine.fail(f"test -e {policy()}/lent.txt")
        machine.wait_for_unit("losos-fscrypt-kindashared.service")
        machine.fail(f"test -e {kinda_policy()}/local.txt")
        # Nothing of the old owner is left anywhere on /persist but the
        # bucket, which holds ciphertext.
        left = machine.succeed(f"grep -rlaF '{TRACE}' /persist --exclude-dir=minio 2>/dev/null || true")
        assert left.strip() == "", f"the erase left the old owner's data in: {left}"
        machine.succeed(
            "test \"$(git -C /etc/nixos rev-list --all --count)\" = 1",
            "test \"$(git -C /etc/nixos log -1 --format=%s)\" = 'losos install'",
            "git -C /etc/nixos diff --quiet HEAD",
        )
        machine.fail(f"git -C /etc/nixos log -p | grep -F '{TRACE}' >/dev/null")
        # Nor in the disk's free blocks: rm alone leaves the bytes there.
        machine.fail(f"grep -qaF '{TRACE}' /dev/vda")
        machine.fail("test -e /persist/.losos-factory-wipe-fill")
        machine.succeed(
            "grep -qF 'published weights' /var/lib/private/ollama/models/blobs/sha256-weights",
            "test \"$(cat /var/lib/losos-unlock/slot)\" = 1",
            "test -e /var/lib/nixos/kept-by-the-wipe",
            "test -e /var/lib/userborn/kept-by-the-wipe",
        )
        report = json.loads(machine.succeed("cat /var/lib/losos-erase/report.json"))
        assert report["hadEdge"] is False and report["erasedAt"] > 0, report
        # The bucket is somewhere the wipe does not reach. mc keeps its alias
        # under /root, which is the tmpfs root, so it is set again.
        machine.wait_for_unit("minio.service")
        machine.wait_for_open_port(9000)
        machine.succeed(
            "mc alias set local http://127.0.0.1:9000 boxbackup boxbackup-secret-123",
            "mc ls local/box-backups | grep -c .",
        )
        assert api("GET", "/api/recovery")["code"] != old_code

    with subtest("a restore with the wrong code is refused in plain words"):
        set_bucket()
        api("POST", "/api/backup/restore", {"code": "not a code"}, expect=400)
        api("POST", "/api/backup/restore", {"code": "0f8fad5b-d9cb-469f-a165-70867728950e"})
        job = machine.wait_until_succeeds(
            f"curl -fsS -H 'Authorization: Bearer {token()}' http://127.0.0.1:8082/api/backup "
            "| jq -e '.job.state == \"failed\"'",
            timeout=300,
        )
        job = api("GET", "/api/backup")["job"]
        assert job["message"] == "the recovery code does not open this backup", job

    with subtest("the right code brings everything back"):
        api("POST", "/api/backup/restore", {"code": old_code.upper()})
        wait_job("done")
        machine.succeed(
            f"grep -qF '{NOTE}' /var/lib/losos-cloud/notshared/files/note.txt"
        )
        row = machine.succeed("sqlite3 /var/lib/losos-repos/git.db 'select body from notes'")
        assert row.strip() == ROW, row
        event = machine.succeed("sqlite3 /var/lib/losos-cloud/cloud.db 'select body from events'")
        assert event.strip() == EVENT, event
        p = policy()
        machine.succeed(f"fscrypt status {p} | grep -c '^Unlocked: *Yes'")
        machine.succeed(f"grep -qF '{SHARED_NOTE}' {p}/lent.txt")
        k = kinda_policy()
        machine.succeed(f"fscrypt status {k} | grep -c '^Unlocked: *Yes'")
        machine.succeed(f"grep -qF '{KINDA_NOTE}' {k}/local.txt")
        assert api("GET", "/api/recovery")["code"] == old_code
        machine.fail("test -e /run/losos/restore-code")
        machine.fail("test -e /var/lib/losos-backup/restore")
  '';
}
