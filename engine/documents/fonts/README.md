# The font pack

Faces by role (`fonts.json`), each from its family's own upstream release, with its license in `LICENSES/`:

- `text/`, `math/`: Libertinus Serif and Libertinus Math, [Libertinus v7.051](https://github.com/alerque/libertinus/releases/tag/v7.051), SIL Open Font License 1.1 (`Libertinus-OFL.txt`).
- `mono/`: DejaVu Sans Mono, [DejaVu fonts 2.37](https://github.com/dejavu-fonts/dejavu-fonts/releases/tag/version_2_37), Bitstream Vera license; DejaVu's changes are public domain (`DejaVu-LICENSE.txt`).
- `ui/`, `web/`: Inter Variable and its upstream woff2 copies, [Inter v4.1](https://github.com/rsms/inter/releases/tag/v4.1), SIL Open Font License 1.1 (`Inter-LICENSE.txt`).

The files are upstream's, unchanged (5.28 MiB of fonts and licenses). A font is added only with its license file.

The pack is built into the `devagotchi` binary (`src/fonts/mod.rs`: `fonts.json`, every face it lists and the license texts; not `web/`, which nothing in the binary serves), so nothing is copied beside it. A face added to `fonts.json` is added to `EMBEDDED_FILES` there too; a test holds the two to the same list.
