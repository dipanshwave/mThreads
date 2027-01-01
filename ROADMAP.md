# Roadmap

This is where mThreads is heading. Every item has (or will have) an issue. Comment there to claim one, or to discuss how to build it. Items marked **good first issue** are small and well-scoped, which makes them a great way to make your first contribution.

Have an idea that isn't here? Open a [feature request](https://github.com/dipanshwave/mThreads/issues/new/choose) or start a [discussion](https://github.com/dipanshwave/mThreads/discussions).

## Next up (v0.2.x)

- **Video thumbnails** for video file entities (e.g. a frame grabbed with ffmpeg when it is installed)
- **More free data sources**
  - urlscan.io: Domain → scanned URLs *(good first issue)* ([#9](https://github.com/dipanshwave/mThreads/issues/9))
  - abuse.ch URLhaus: Domain/URL → malware URLs *(good first issue)* ([#10](https://github.com/dipanshwave/mThreads/issues/10))
  - GreyNoise Community: IP → scanner/benign classification *(good first issue)* ([#11](https://github.com/dipanshwave/mThreads/issues/11))
  - AlienVault OTX: passive DNS and pulses
- **GEXF export** for Gephi *(good first issue)* ([#12](https://github.com/dipanshwave/mThreads/issues/12))
- **Keyboard-shortcut help window** *(good first issue)* ([#13](https://github.com/dipanshwave/mThreads/issues/13))
- **Offline parser tests** for each transform family, using saved API responses *(good first issue)* ([#14](https://github.com/dipanshwave/mThreads/issues/14))
- **Upgrade egui/eframe** to the latest release ([#21](https://github.com/dipanshwave/mThreads/issues/21))

## v0.3: mobile app

- **Mobile app (Android first, then iOS).** Open, review and grow investigations on a phone or tablet. egui already runs on Android, so most of the code can be shared. The work is a touch-friendly layout (the ribbon and side panels don't fit a phone screen), opening and sharing files through the system share sheet, and packaging for the app stores.

## Later

- **Timeline view.** Lay out entities that carry dates (certificates, commits, WHOIS events, posts) along a time axis. ([#18](https://github.com/dipanshwave/mThreads/issues/18))
- **STIX 2.1 import/export** to exchange data with threat-intel platforms ([#19](https://github.com/dipanshwave/mThreads/issues/19))
- **Packages:** Flatpak, AUR, Scoop, winget, Homebrew ([#17](https://github.com/dipanshwave/mThreads/issues/17))
- **Plugin transforms over HTTP**, so a transform server can be shared by a team
- **Graph diff.** Compare two saved investigations and highlight what changed.
- **Translations** of the user interface

## Done

- **macOS version** for Apple Silicon Macs (M1 or newer), in v0.2.5 ([#16](https://github.com/dipanshwave/mThreads/issues/16))
- **Rich media on entities**: real documents, images and videos as linked entities, person photos on the graph ([#15](https://github.com/dipanshwave/mThreads/issues/15))
- **Vector icons** for entity types ([#20](https://github.com/dipanshwave/mThreads/issues/20))

See [CHANGELOG.md](CHANGELOG.md) for everything else.
