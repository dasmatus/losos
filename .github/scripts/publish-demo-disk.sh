#!/usr/bin/env bash
# Push the demo disk to GHCR as a container image, with the disk under /disk/,
# where the rented machines' runner looks (backend/machine/src/unpack.rs). The
# edge's machine catalogue (edge/registrar/vm-images.json) starts LosOS
# replicas from its `stable` tag. Compressed, because every replica pulls it
# whole. ci.yml's release-media job runs this.
#
# Usage: publish-demo-disk.sh <qcow2> <subjects>
#   <subjects>    checksum list the image's digest is added to, for the
#                 build attestation
#   TAG, REPO, ACTOR, GH_TOKEN   what to push, where and as whom (required)
#   MOVES_STABLE  "true" moves the `stable` tag too
set -euo pipefail

[ "$#" -eq 2 ] || { echo "usage: $0 <qcow2> <subjects>" >&2; exit 2; }
qcow2="$1"
subjects="$2"
image="ghcr.io/${REPO,,}-demo-containerdisk"

context=$(mktemp -d)
trap 'docker logout ghcr.io || true; rm -rf "$context"' EXIT
nix shell nixpkgs#qemu-utils -c qemu-img convert -c -O qcow2 "$qcow2" "$context/losos-demo.qcow2"
printf '%s\n' 'FROM scratch' 'ADD --chown=107:107 losos-demo.qcow2 /disk/' > "$context/Dockerfile"

printf '%s' "$GH_TOKEN" | docker login ghcr.io --username "$ACTOR" --password-stdin
docker build \
  --label "org.opencontainers.image.source=https://github.com/${REPO}" \
  --label "org.opencontainers.image.version=${TAG}" \
  --label "org.opencontainers.image.description=LosOS demo disk for rented virtual machines" \
  --tag "${image}:${TAG}" "$context"
docker push "${image}:${TAG}"

# The registry's digest, which `docker push` has just recorded.
pushed=$(docker image inspect --format '{{index .RepoDigests 0}}' "${image}:${TAG}")
echo "${pushed#*@sha256:}  ${image}" >> "$subjects"

if [ "${MOVES_STABLE:-}" = true ]; then
  docker tag "${image}:${TAG}" "${image}:stable"
  docker push "${image}:stable"
fi
docker image rm "${image}:${TAG}" "${image}:stable" 2>/dev/null || true
