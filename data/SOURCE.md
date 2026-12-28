# The data

`content.db` and the search index `index/` are the encyclopedia's content, about 1.3 GB. They are not in git. They are one
archive, `talib-data-1.tar.zst` (about 600 MB), on the release `data-1`:

    https://github.com/studentofknowledge1/hadeth-encyclopedia/releases/tag/data-1

To build the program, fetch it, check it and unpack it, in the repository's root (it holds the paths `data/…`), then check
the files:

```sh
curl -fLO https://github.com/studentofknowledge1/hadeth-encyclopedia/releases/download/data-1/talib-data-1.tar.zst
echo '3bcc5333369328f6cb93e94e5c9a62e0cca205f024bbec35636291134fa90780  talib-data-1.tar.zst' | sha256sum -c
tar --zstd -xf talib-data-1.tar.zst
sha256sum -c data/SOURCE.md
```

`scripts/get-data.sh` does the same and leaves no archive. The last command reads the lines below, and warns about the other
lines of this file. The archive was made with `scripts/data-archive.sh`: the same files give the same archive (GNU tar 1.35,
zstd 1.6.0).

    1c7be9ed6d68b197c2174b0377c7dede5e64cecf9f98e93845e18b1889a3f29d  data/content.db
    b28e97b9577051938a71442ea48c3c5274969cf766211b4cbc55e97388cc667e  data/index/.managed.json
    02fc3766a9fd151653c76bea17a75ec29c42596984d166e00da2b94f3cb52e59  data/index/68c532e031eb49ea82ac48128c8b9dda.fast
    48f235c54b1986778c8072cfe1bc54c7d4fba661036d3c05476953b53c78181f  data/index/68c532e031eb49ea82ac48128c8b9dda.fieldnorm
    5491a03f768447c9213ed030f8ff328780f179059aac8ad64aa4d4a82c62513d  data/index/68c532e031eb49ea82ac48128c8b9dda.idx
    63f0deef38b7776c4d4f7b50cebe871e644557a27de83d5dc94ee8d2ba9d11ed  data/index/68c532e031eb49ea82ac48128c8b9dda.pos
    37637f6c1fa9cf5c233e767a140b38f085a4cafa791f730c37c4306ff8e02687  data/index/68c532e031eb49ea82ac48128c8b9dda.store
    db3d5dc282d39b6b9ba81701f2736d6a5427062d2cef826133f3fbc5111bf903  data/index/68c532e031eb49ea82ac48128c8b9dda.term
    68dbbffc7776708d44da61b188d4f49a914a54964767f9e11566bb60594c18b8  data/index/dict.bin.zst
    f5a1bd19bacffd223589f750d842d174cc0c16b791f5c897304706520da1d6c4  data/index/manifest.json
    50a67b9352b3fbedc3742c511011a442cb741caa44c503efd49dd4ba126603c5  data/index/meta.json

**What they are.** `content.db` is an SQLite database: the books, their texts, chains, narrators, judgments and
services, its text columns compressed (`talib-core`'s `packed.rs`; every table is described in
`crates/talib-core/schema/schema.json`). `index/` is the search index of the hadith books, 339,607 documents. The index
cannot be made again from `content.db`: it was built from morphological tables that are not part of the data. Keep both as
they are.

**Is it whole.** `talib-cli check` says `PRAGMA integrity_check`, the foreign key violations (none), and whether the
markup index equals the one rebuilt from the markup of every text; with `--against <content.db>` also whether each
table has the same rows as the other file's:

    cargo run --release -p talib-cli -- check --db data/content.db

content.db is the master: the app and the tools read only it and the index.

**The chain to the built data.** `talib-cli pack` records the sha256 of content.db above as `source_sha256` in the
packed data's `manifest.json`, the sha256 of each packed file, and the xxHash3-128 of every file the first-start build
makes from them (the build is deterministic: pack runs it once to know them). The app compares its built data with
those sums at the first start and again at every start, and builds it again when they differ; its settings show
`source_sha256`, the sum on the first line above.
