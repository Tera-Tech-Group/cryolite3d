#!/usr/bin/env bash
# Size Cargo's parallel compiles to the memory the job may use, not to the CPUs it sees: inside a
# sandbox (gVisor on the shared untrusted boxes) nproc reports the host's cores while the memory
# limit is the sandbox's, and one rustc per core on the big crates runs out of memory (rustc
# killed, "exit status: 2" with no diagnostic). Sets CARGO_BUILD_JOBS for the rest of the job.
# Where the memory can't be read (some runners don't expose /proc/meminfo), it sets nothing and
# Cargo keeps its default: sizing is an optimisation and must never fail the job.
# Usage: build-jobs.sh [GB_PER_JOB] (default 3)
#
# GitHub-hosted ubuntu-24.04 reports about 14 GB and 4 CPUs. At 3 GB per job that starts four
# rustc or Clippy processes, and compiling solidcraft-ui-egui then shuts the runner down (exit
# 143). Those runners use 7 GB per job, at most two jobs, no debug info, and free unused SDKs.
# A Blacksmith runner (CI_RUNNER starts with blacksmith) keeps the 3 GB default and debug info.
set -uo pipefail
per_job=${1:-3}
github_hosted=false
case "${CI_RUNNER:-}" in
  blacksmith*) ;;
  *)
    if [ "${RUNNER_ENVIRONMENT:-}" = github-hosted ]; then
      github_hosted=true
    fi
    ;;
esac
if [ "$github_hosted" = true ] && [ -z "${1:-}" ]; then
  per_job=7
fi
if [ "$github_hosted" = true ]; then
  # Unused language SDKs on the GitHub image. Leave the hosted tool cache and Docker alone:
  # later steps may still need them. A failed delete must not fail the job.
  sudo rm -rf /usr/share/dotnet /usr/local/lib/android /opt/ghc /usr/local/share/boost \
    /usr/share/swift /usr/local/.ghcup || true
  df -h / "${GITHUB_WORKSPACE:-.}" || true
  if [ -n "${GITHUB_ENV:-}" ]; then
    {
      echo "CARGO_PROFILE_DEV_DEBUG=0"
      echo "CARGO_PROFILE_CI_DEBUG=0"
      echo "CARGO_PROFILE_TEST_DEBUG=0"
      echo "CARGO_PROFILE_RELEASE_DEBUG=0"
    } >> "$GITHUB_ENV"
  fi
fi
kb=
if [ -r /proc/meminfo ]; then
  kb=$(awk '/MemAvailable/{print $2}' /proc/meminfo)
fi
# A cgroup limit, where there is one, can be lower than what /proc/meminfo reports.
for f in /sys/fs/cgroup/memory.max /sys/fs/cgroup/memory/memory.limit_in_bytes; do
  if [ -r "$f" ]; then
    limit=$(cat "$f")
    case "$limit" in
      '' | max | *[!0-9]*) ;;
      *) if [ -z "$kb" ] || [ "$((limit / 1024))" -lt "$kb" ]; then kb=$((limit / 1024)); fi ;;
    esac
    break
  fi
done
case "$kb" in
  '' | *[!0-9]*)
    echo "build-jobs: memory not readable here; leaving CARGO_BUILD_JOBS to Cargo's default"
    exit 0
    ;;
esac
cpus=$(nproc 2>/dev/null || echo 1)
jobs=$((kb / 1048576 / per_job))
if [ "$jobs" -lt 1 ]; then jobs=1; fi
if [ "$jobs" -gt "$cpus" ]; then jobs=$cpus; fi
if [ "$github_hosted" = true ] && [ "$jobs" -gt 2 ]; then jobs=2; fi
echo "build-jobs: $((kb / 1048576)) GB available, $cpus CPUs -> CARGO_BUILD_JOBS=$jobs"
echo "CARGO_BUILD_JOBS=$jobs" >> "$GITHUB_ENV"
