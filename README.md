# `Kaspa NG`

[<img alt="github" src="https://img.shields.io/badge/github-elldeeone/kaspa--ng-8da0cb?style=for-the-badge&labelColor=555555&color=8da0cb&logo=github" height="20">](https://github.com/elldeeone/kaspa-ng)
<img src="https://img.shields.io/badge/platform-native-informational?style=for-the-badge&color=50a0f0" height="20">
<img src="https://img.shields.io/badge/platform-wasm32-informational?style=for-the-badge&color=50a0f0" height="20">
<img src="https://img.shields.io/github/actions/workflow/status/elldeeone/kaspa-ng/ci.yaml?branch=master&style=for-the-badge" height="20">

<p align="center" style="margin:32px auto 0px auto;text-align:center;font-size:10px;color:#888;">
<img src="https://aspectron.org/images/projects/kaspa-ng-screen-01.png" style="display:block;max-height:320px;max-width:524px;width:524px;height:auto;object-fit:cover;margin: 0px auto 0px auto;"><br/><sup>RUSTY KASPA P2P NODE &bull; KASPA WALLET &bull; BLOCKDAG VISUALIZER</sup></p>

## Features

This software incorporates the following functionality:
- Rusty Kaspa p2p Node
- Kaspa wallet based on the Rusty Kaspa SDK
- Rusty Kaspa CLI wallet
- BlockDAG visualizer
- Remote node connectivity

This project is built on top of and incorporates the [Rusty Kaspa](https://github.com/kaspanet/rusty-kaspa) core framework.

This software is ideological in nature with a strong focus on architecture and decentralization. It is a unified codebase tightly coupled with the Rusty Kaspa project. Fully written in Rust, it is available as a high-performance desktop application on all major operating systems (Windows, Linux and MacOS) as well as in major web browsers. It does not rely on any JavaScript or Web frameworks, which greatly strengthens its security profile. The Web Browser extension based on this infrastructure is currently under development.

You can find more information about this project at [https://aspectron.org/en/projects/kaspa-ng.html](https://aspectron.org/en/projects/kaspa-ng.html).

## Upgrading the integrated node

This fork embeds [Rusty Kaspa 2.3.0](https://github.com/kaspanet/rusty-kaspa/releases/tag/v2.3.0). On first launch with an older UTXO index, the node rebuilds that index from the local consensus database. Kaspa NG passes `--yes`, so the rebuild starts automatically. Allow extra startup time and avoid running two nodes against the same data directory.

## Upstream releases

- You can obtain the latest binary redistributables from the [Releases](https://github.com/aspectron/kaspa-ng/releases) page.
- You can access the official Web App online at [https://kaspa-ng.org](https://kaspa-ng.org).

## Building

Build from a Git checkout with Rust 1.96 or newer. CI uses Rust 1.100.1. Install the [Rusty Kaspa build prerequisites](https://github.com/kaspanet/rusty-kaspa/blob/v2.3.0/README.md). Cargo builds the pinned node and SDK with the application.

In addition, on linux, you need to install the following dependencies:

#### Ubuntu/Debian:
```bash
sudo apt-get update
sudo apt-get install clang libclang-dev libgtk-3-dev protobuf-compiler
```

#### Fedora:
```bash
sudo dnf install glib2-devel atk-devel gtk3-devel
```

#### Running as Native App
```bash
cargo run --locked --release
```

#### Running as Web App
```bash
rustup target add wasm32-unknown-unknown
cargo install trunk --version 0.22.3 --locked
trunk serve --locked --release
```
Access via [http://localhost:8080](http://localhost:8080)

While the application is a static serve, you can not load it from the local file system due to CORS restrictions. Due to this, a web server is required. This application is designed to be built with [Trunk](https://trunkrs.dev/) and is served from the `dist/` folder.  This is a self-contained client-side application - once the application is loaded, the web server is no longer required.

#### Running Headless

Kaspa NG application binary can be started in 3 ways:
- `kaspa-ng` - starts Kaspa NG in the default desktop mode
- `kaspa-ng --daemon [rusty-kaspa arguments]` - starts Kaspa NG as a Rusty Kaspa p2p node daemon
- `kaspa-ng --cli` - starts Kaspa NG as a Rusty Kaspa CLI wallet

If you need access to the wallet in a headless environment, you can start Kaspa NG in daemon mode and then use the CLI wallet to access the wallet.

#### Software Rendering for Windows x64 VMs

Kaspa NG uses OpenGL.  Due to that, Kaspa NG may have problems powering up on the legacy hardware or inside of virtualization platforms that do not support hardware acceleration.

To address this, you can use Mesa 3d Software Emulation library.
Mesa 3d library build is available for download from the `resources/windows/mesa3d` folder of this repository.  
Simply extract the archive and place the `opengl32.dll` file in the same folder as the `kaspa-ng.exe` executable.

This library build was placed in this repository for direct download on 2025-05-14.
The original build was created by Federico Dossena at [https://fdossena.com/?p=mesa/index.frag](https://fdossena.com/?p=mesa/index.frag).

#### Solo Mining

You can use the following stratum bridge to solo mine with Kaspa NG: https://github.com/rdugan/kaspa-stratum-bridge/releases
In order to allow for mining, you need to enable gRPC interface in the Settings panel (*'Local'* if running the stratum bridge on the same machine, *'Any'* if running the stratum bridge on a different machine).
In the stratum configuration setup kaspa_address of the machine running Kaspa NG (`127.0.0.1` if local) and use `stratum+tcp://<stratum bridge ipv4 address>:(5555)`.

## License

Licensed under a [PROPRIETARY MIT-style Open Source LICENSE](LICENSE) with the following restrictions: 
_You are expressly prohibited from using, adapting, or integrating this software into any cryptocurrency network or related technology other than the specified intended network for which it is developed - The Kaspa BlockDAG cryptocurrency network._

## Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, shall be licensed as above, without any
additional terms or conditions.

## Donations

If you are a Kaspa investor, please consider supporting this project. The funds will be used to cover operational costs and further the project's functionality. 

`kaspa:qq2efzv0j7vt9gz9gfq44e6ggemjvvcuewhzqpm4ekf4fs5smruvs3c8ur9rp`
