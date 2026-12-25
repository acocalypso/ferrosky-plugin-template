# My plugin

A plugin for [Ferrosky](https://github.com/acocalypso/ferrosky). The
[developer documentation](https://github.com/acocalypso/ferrosky/blob/main/docs/PLUGINS.md) explains everything a
plugin can do, starting with a tutorial.

## Try it

```sh
cargo build --release
ferrosky plugin keygen my-plugin.key     # once; keep this file to yourself
ferrosky plugin pack
ferrosky plugin sign --key my-plugin.key dist/*.zip dist/*.tar.gz
ferrosky plugin install --archive dist/<archive> --public-key <the line keygen printed>
```

`ferrosky plugin logs my-plugin` shows what the plugin writes to its standard output and error.

## Release

1. Store the content of `my-plugin.key` as the repository secret `FERROSKY_PLUGIN_KEY`
   (Settings > Secrets and variables > Actions).
2. Raise the version in `Cargo.toml` **and** `plugin.toml`.
3. Push a tag such as `v0.1.0`. The workflow builds, packs and signs the plugin for every system
   and puts the files into a GitHub release.

## Into the catalogue

`ferrosky plugin catalog-entry` writes the entry for the release. Send it as a pull request to
[ferrosky-plugins](https://github.com/acocalypso/ferrosky-plugins).
