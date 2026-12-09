# ntqq-sign-server

Lagrange V2 compatible Linux NTQQ sign server.

## Supported Versions

This project follows a rolling-update model. The currently supported version is defined in [`src/version.rs`](src/version.rs). You can also modify the code to support other versions.

Download the matching QQ binary [here][download_link]. You will need some [*magic*][magic] to bypass the signature check.

## Configuration

See [`config.toml`](config.toml).

## Build & Run

```bash
cargo build --release
./path/to/ntqq-sign-server /path/to/config.toml
```

## Extra Endpoints

The server also exposes an `/appinfo` endpoint, which returns the current [`AppInfo`](src/version.rs).

[magic]: https://gitlab.com/findlayfeng1/linuxqq-appimage/-/blob/master/download.sh
[download_link]: https://qqdl.gtimg.cn/qqfile/QQNTV2/9.9.38/release/94678ac2/QQ_3.2.36_261202_x86_64_01.AppImage
