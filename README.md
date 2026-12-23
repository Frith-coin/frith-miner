# frith-miner

Mines Frith with your processor and graphics cards. Not independently audited.

## Run

Make a wallet with `frith-wallet` first. Then either

    frith-miner -o POOL      mine for a pool
    frith-miner --node       mine alone, with frith-node running

`POOL` looks like `ID@HOST:PORT`. A shared pool pays for work done. A solo pool pays the whole
block, less its fee, to whoever finds it. Pools see which wallet they pay, not your internet
address.

**It uses the whole computer unless you limit it:**

    -t 4               use 4 processor threads (0 for none)
    --no-gpu           don't use graphics cards
    --card NAME        use only this card (--list-cards shows them)
    -a 0               only RandomX (1 Argon2id, 2 Autolykos)
    --intensity 50     mine half of the time
    --max-temp 85      slow down above 85 °C (Linux)

Other options:

    -d DIR             pay the wallet in DIR
    --node-dir DIR     use the node started with --datadir DIR
    --max-fee 3        highest pool fee to accept, in percent
    --accept-terms     accept changed pool terms

While it runs, type `h` for speed, `p` to pause, `r` to resume, `t` for temperature or `q` to
quit, then Enter.

Graphics card mining needs about 2.5 GB of card memory. It has been tested on one NVIDIA card,
not on AMD.

## Build

```sh
cargo build --release --locked
```

Windows needs GCC on `PATH`. Linux needs a C compiler, pkg-config and `libssl-dev`. Shared
code and documents are in [frith-node](https://github.com/Frith-coin/frith-node).

## License

MIT. [Credits](CREDITS.md), [third-party licenses](THIRD_PARTY_LICENSES.txt).
