#!/bin/bash
# package-round.sh [BRANCH]: builds the RPM of a local branch (default hold/g21) from a clone with the whole history, so that the
# release has its number, checks its needs, updates it over the package in the container chora-pkg and starts each look as a user.
# Run it when nothing else builds: it takes about 13 minutes. The package: wt/fix/target/rpm-out
set -eu
cd /home/user/wt/fix
export DOCKER_HOST=unix:///var/run/docker.sock CHORA_ENGINE=docker
clone=target/rpmrepo out=target/rpm-out
[ -d $clone ] || { git clone -q --no-hardlinks "$(git rev-parse --git-common-dir)" $clone && ln -s ../pkgsrc/target $clone/target; }
git -C $clone fetch -q "$(git rev-parse --git-common-dir)" "${1:-hold/g21}"
git -C $clone checkout -q --detach FETCH_HEAD
number=$(git -C $clone rev-list --count HEAD).g$(git -C $clone rev-parse --short HEAD)
tests/fedora.sh bash -c "git config --global --add safe.directory '*'; cd $clone && dist/build-rpm.sh ../rpm-out && tests/gate-package-deps.sh --rpm ../rpm-out/*$number*.rpm" >/tmp/xr/rpm-round.txt 2>&1 ||
    { tail -20 /tmp/xr/rpm-round.txt; exit 1; }
rpm=$(ls $out/*"$number"*.rpm)
docker start chora-pkg >/dev/null
docker cp "$rpm" chora-pkg:/root/new.rpm
docker cp $clone/tests chora-pkg:/opt/t/
docker exec chora-pkg sh -c "chmod -R a+rX /opt/t; dnf upgrade -y --disablerepo='*' /root/new.rpm 2>&1 | grep -E 'chora|Complete|rror'; rpm -q chora; rpm -V chora; chora --version"
docker exec -u guest -w /home/guest -e HOME=/home/guest chora-pkg /opt/t/tests/gate-package-starts.sh
docker stop -t 5 chora-pkg >/dev/null
echo "package: $PWD/$rpm"
