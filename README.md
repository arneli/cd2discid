# cd2discid

`cd2discid` is a small Rust CLI for extracting a DiscID from an audio CD.

## Usage

```bash
cd2discid --input /dev/sr0
```

The program prints the DiscID to standard output.

## Options

- `-i`, `--input <PATH>`: Path to the input CD device (e.g., `/dev/sr0` on Linux). This option is required.

## Install

```bash
cargo install --path .
```

## License

MIT License. See `LICENSE` for details.
