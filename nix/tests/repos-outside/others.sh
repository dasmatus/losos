# GitLab's group `octo` with one project, and the same code on a Git server
# with no API, for the folder site.py answers from.
#
#   others.sh FOLDER WORK
set -euo pipefail
folder=$1 work=$2
api=$folder/gitlab.com/api/v4
head=$(git -C "$work" rev-parse less)
mkdir -p "$folder/gitlab.com/octo" "$folder/git.example" "$api/groups/octo" "$api/projects/octo%2Fgarden"
cp -r "$folder/github.com/octo/garden.git" "$folder/git.example/garden.git"
cp -r "$folder/github.com/octo/garden.git" "$folder/gitlab.com/octo/garden.git"
git -C "$folder/gitlab.com/octo/garden.git" update-ref refs/merge-requests/1/head "$head"
git -C "$folder/gitlab.com/octo/garden.git" update-server-info

garden='{"path_with_namespace":"octo/garden","description":"Beds","default_branch":"main","visibility":"private"}'
octo='{"username":"octocat"}'
day=2025-03-02T10:00:00.000Z
echo '{"id":1}' > "$api/groups/octo.json"
echo "[$garden]" > "$api/groups/octo/projects.json"
echo "$garden" > "$api/projects/octo%2Fgarden.json"
cd "$api/projects/octo%2Fgarden"
cat > issues.json << JSON
[{"iid":4,"title":"Slugs","description":"","state":"opened","author":$octo,"labels":[],"user_notes_count":0,
  "created_at":"$day","updated_at":"$day","closed_at":null}]
JSON
cat > merge_requests.json << JSON
[{"iid":1,"title":"Water less","description":"","state":"opened","author":$octo,"labels":[],"user_notes_count":0,
  "sha":"$head","source_branch":"less","target_branch":"main","source_project_id":2,"target_project_id":1,
  "created_at":"$day","updated_at":"$day","merged_at":null,"closed_at":null}]
JSON
