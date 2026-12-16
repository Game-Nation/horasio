# World skill

- Read/write only synthetic temporary worlds or authorized isolated copies;
  never touch or commit a live world or Mojang assets.
- Validate region header locations, file extents, compressed and decompressed
  lengths before indexing or allocating. Test corrupt, truncated and boundary
  cases; use disposable 1.16.5 Java oracle data before claiming parity.
- Plain-client join plus Anvil chunk loading is M1 only after a real observed
  client session and chunk evidence, not merely a build or a synthetic test.
