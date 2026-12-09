# 0005. Spotify as an opt-in plugin

- Status: accepted
- Date: 2026-12-09

## Context
The owner has Spotify Premium and wants Sintra to play from it in Discord. The
only open-source path is librespot. Spotify's Developer Policy forbids AI and
voice assistants (III.3) and playback to several simultaneous listeners (III.4),
and in August 2026 Spotify broke third-party logins. The fix is only on
librespot's `dev` branch.

## Decision
Ship Spotify behind a Cargo feature and a config switch, both off by default.
Pin librespot to a git commit with device-authorization login. Default music
sources are internet radio, SoundCloud and YouTube through yt-dlp, and local
files.

## Consequences
- "Синтра, включи джаз" works out of the box through internet radio.
- Users who enable Spotify accept the account risk; the docs state it.
- Spotify support may break when Spotify changes its protocol.
