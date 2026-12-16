# The apps repo's shell functions for the losos-apps job (job.nix): the
# repo is written as `notshared`, so root never follows a path the user
# could have laid. Root reads the app's source and hands it over as tar.
{ appsRepo, podmanHome }:
''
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
