# Changelog

## Unreleased

### Fixed

- Windows installer screens use the Burnrate application icon in place of the Patch flower.
- Failed quota requests preserve the last reading without treating it as fresh or generating usage alerts.
- Expired cached windows wait for a confirmed reading instead of assuming zero usage.
- Weekly subscription estimates require fresh weekly quota data; short windows and session counts no longer substitute for it.

### Changed

- Navigation uses plain text tabs and an active underline; empty task counts stay hidden. Serif display typography is reserved for the wordmark and large headings, with sans-serif text for controls and labels.
- Subscription amounts are labelled as estimates of used/unused shares in Turkish, English and German, with the calculation explained.
- Privacy documentation includes quota services, GitHub version checks and local storage.
- Release packages are validated, accompanied by SHA-256 checksums and collected into a draft only after both platform jobs pass; Windows NSIS lifecycle checks run on a disposable runner.
