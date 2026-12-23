# SigmaOS-reflector

Mirror reflector service for SigmaOS with latency-based mirror ranking.

## Purpose

Automatically finds and ranks the fastest Arch Linux mirrors based on latency and throughput. Inspired by the `reflector` tool used in Arch Linux and SigmaOS, this component provides:

- Automatic mirror discovery and ranking
- GeoIP-based mirror selection
- Country-specific mirror filtering
- Protocol selection (HTTP/HTTPS/rsync)
- Periodic mirror list updates

## Features

- **Auto-detection**: Finds fastest mirrors automatically
- **GeoIP filtering**: Prioritize mirrors in your country/region
- **Protocol support**: HTTPS, HTTP, rsync
- **Score-based ranking**: Sort by latency, speed, or combined score
- **Systemd integration**: Runs as a service/timer
- **Manual refresh**: On-demand mirror updates

## Usage

```bash
# Update mirrors automatically
sigmaos-reflector --update

# Show current mirror list
sigmaos-reflector --list

# Test mirror speed
sigmaos-reflector --test

# Manual update with options
sigmaos-reflector --country US --protocol https --sort rate --save /etc/pacman.d/mirrorlist

# Interactive mode
sigmaos-reflector --interactive
```

## Configuration

Configuration file: `/etc/sigmaos/reflector.conf`

```ini
# Protocol preference (https, http, rsync)
protocol=https

# Country code for geoIP filtering (optional)
country=US

# Sort method (rate, latency, combined)
sort=rate

# Number of mirrors to keep
keep=5

# Update interval in hours
update_interval=24
```

## What's next

- Declared next milestone: Add geoIP-based mirror selection
- Regression-watch: keep parity audits green, respond to fleet issues, and document behavior changes in `wiki/`.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS-pacman](https://github.com/AaryanSinghChauhan09/SigmaOS-pacman) — Package manager
- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — ISO build system
