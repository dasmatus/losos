# The apps repo helpers of losos-apps (job.nix): the owner's own Git
# repository of the Compose files of their `notshared` apps. Shell text,
# spliced into the job, which sets $release and $dir.
{ appsRepo, podmanHome }:
''
  # The apps repo, written as `notshared` so that root never follows a
  # path the user could have laid. Root reads the app's source (root's
  # alone) and hands it over as a tar stream.
  repo_git() {
    runuser -u notshared -- env HOME=${podmanHome} GIT_CONFIG_NOSYSTEM=1 GIT_CONFIG_GLOBAL=/dev/null \
      git -C ${appsRepo} -c user.name=LosOS -c user.email=apps@losos.local "$@"
  }
  as_owner() { runuser -u notshared -- "$@"; }
  repo_commit() {
    repo_git add --all -- "$release" || return 1
    repo_git diff --cached --quiet || repo_git commit --quiet --message "$1"
  }
  repo_store() {
    local verb=Install
    if [[ ! -d ${appsRepo}/.git ]]; then
      as_owner mkdir -p ${appsRepo} || return 1
      repo_git init --quiet --initial-branch=main || return 1
    fi
    [[ -e ${appsRepo}/$release ]] && verb=Update
    as_owner rm -rf "${appsRepo}/$release" || return 1
    as_owner mkdir "${appsRepo}/$release" || return 1
    tar -C "$dir/source" -cf - compose.yaml files \
      | as_owner tar -C "${appsRepo}/$release" -xf - || return 1
    repo_commit "$verb $release"
  }
''
