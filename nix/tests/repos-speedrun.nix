# The speedrun half of nix/tests/repos.nix, spliced into its script:
# every repository has a speedrun store that exports back to the same
# SHA-1s, and speedrun clones and pushes over the address git uses.
{ lososPkgs }:
''
  with subtest("every repository has a speedrun store that gives back the same SHA-1s"):
      # The repository seeded before start gets its store from the first pass,
      # a new one from its creation, and each git push is taken in.
      def same_refs(path):
          box.succeed("rm -rf /tmp/rebuilt && install -d -o losos-repos /tmp/rebuilt")
          box.succeed(
              f"runuser -u losos-repos -- ${lososPkgs.speedrun}/bin/speedrun mirror export"
              f" --store {REPOS}/{path}.speedrun /tmp/rebuilt/{path}.git"
          )
          refs = "for-each-ref --format='%(refname) %(objectname)'"
          a = box.succeed(f"git -c safe.directory='*' -C {REPOS}/{path}.git {refs}")
          b = box.succeed(f"git -c safe.directory='*' -C /tmp/rebuilt/{path}.git {refs}")
          return a.strip() != "" and a == b

      def wait_same_refs(path, why):
          for _ in range(60):
              if same_refs(path):
                  return
              time.sleep(1)
          raise AssertionError(f"{path}: {why}")

      box.wait_until_succeeds(f"test -d {REPOS}/matus/notes.speedrun", timeout=60)
      box.wait_until_succeeds(f"test -d {REPOS}/notshared/photos.speedrun", timeout=60)
      for path in ["matus/notes", "notshared/photos", "notshared/losos-config"]:
          wait_same_refs(path, "the store does not export the same refs")
          box.succeed(f"git -c safe.directory='*' -C /tmp/rebuilt/{path}.git fsck --strict")

  with subtest("a merge the server makes reaches the store with the state noexec"):
      box.succeed("findmnt -no OPTIONS /var/lib/losos-repos | grep -qw noexec")
      laptop.succeed(
          "cd /tmp/notes && git switch -qc side && echo side > side.md && git add side.md"
          " && git -c user.name=Matus -c user.email=m@x commit -qm 'A side file'"
          " && git push -q origin side && git switch -q main"
      )
      # The push is taken in after git has its answer: let that finish, or a
      # late import could carry the merge over in the hook's place.
      wait_same_refs("matus/notes", "the push did not reach the speedrun store")
      scopes = ["write:repository", "write:issue", "read:user"]
      code, made = forge("adminTokenCreate", {"login": "matus", "input": {"name": "merger", "scopes": scopes, "replace": True}})
      assert code == 200, (code, made)
      merger = made["token"]
      code, pr = forge("pullCreate", repos_at("matus/notes", input={"title": "Side", "head": "side", "base": "main"}), token=merger)
      assert code == 200, (code, pr)
      code, merged = forge("pullMerge", repos_at("matus/notes", number=pr["number"], input={"style": "merge"}), token=merger)
      assert code == 200, (code, merged)
      # No push follows and nothing restarts, so only the hook can do this.
      box.succeed(f"git -c safe.directory='*' -C {REPOS}/matus/notes.git cat-file -e main:side.md")
      wait_same_refs("matus/notes", "the merge did not reach the speedrun store")

  with subtest("speedrun clones and pushes over the address git uses"):
      sr = f"http://{BOX}/git/matus/notes"
      laptop.succeed(f"SPEEDRUN_TOKEN={matus} speedrun clone {sr} /tmp/srnotes")
      assert "more" in laptop.succeed("cat /tmp/srnotes/README.md")
      laptop.succeed(
          "cd /tmp/srnotes && echo 'from speedrun' >> README.md"
          f" && SPEEDRUN_TOKEN={matus} speedrun sync push {sr}"
      )
      # git sees the push at once: it was exported before the answer.
      laptop.succeed("cd /tmp/notes && git pull -q && grep -q 'from speedrun' README.md")
      # And a git push reaches speedrun.
      laptop.succeed(
          "cd /tmp/notes && echo 'from git' >> README.md"
          " && git -c user.name=Matus -c user.email=m@x commit -qam 'From git'"
          " && git push -q origin main"
      )
      laptop.succeed(f"cd /tmp/srnotes && SPEEDRUN_TOKEN={matus} speedrun sync pull {sr}")
      laptop.succeed("grep -q 'from git' /tmp/srnotes/README.md")
      # Someone else's token reads nothing.
      laptop.fail(f"SPEEDRUN_TOKEN={owner} speedrun clone http://{BOX}/git/matus/nothing /tmp/sr2")
      laptop.fail(f"SPEEDRUN_TOKEN={'0' * 40} speedrun clone {sr} /tmp/sr3")
''
