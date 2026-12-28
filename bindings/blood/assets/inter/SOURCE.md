# Inter font files

`inter-latin.woff2` is the Latin subset served for the Inter variable family by Google Fonts CSS. Its declared weight axis is 100–900. It matches the upstream Inter `Version 4.001;git-66647c0bb` build. The source stylesheet, binary URL and SHA-256 are pinned in [`scripts/sync_inter.py`](../../scripts/sync_inter.py).

The upstream metadata and license are at [google/fonts commit 23e54b51](https://github.com/google/fonts/tree/23e54b51ddffbc7713c583748e3bd86f62b1fa4a/ofl/inter). The original SIL Open Font License 1.1 and copyright notice are included in [OFL.txt](OFL.txt).

The exact browser file is also staged in `Porabuild/website/public/poraui-blood/fonts/inter-latin.woff2`. Run `python3 scripts/sync_inter.py --website /path/to/porabuild-website` to verify both font files and both licenses.

The downloaded OFL text has SHA-256 `5b9321a4298cfeb6b34354164a1c3afc3db114569984c502b9b35d988fd58c57`. The distributed copy removes one trailing space on line 21 and preserves all license terms. The verifier pins its normalized digest.
