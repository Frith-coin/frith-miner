# frith-miner

Earns Frith with your processor and graphics cards. Not independently audited.

## Start

Download it from [Releases](https://github.com/Frith-coin/frith-miner/releases), unpack it and keep the
files together.

Make a wallet with `frith-wallet` first. The miner pays into it. Then choose one:

    frith-miner -o POOL      mine for a pool
    frith-miner --node       mine alone, with frith-node running

```
Frith miner 0.1.0
RandomX  1 processor thread
Argon2id 1 processor thread
Found block 5 with Argon2id
Found block 6 with Argon2id
Found block 7 with RandomX
```

While it runs, type `h` for speed, `p` to pause, `r` to resume, `t` for temperature or `q` to
quit, then Enter.

## Which way to mine

| | You are paid | Good for |
|---|---|---|
| Shared pool | often, a little each time | most people |
| Solo pool | a whole block, less the pool's fee, when you find one | luck without running a node |
| Your own node | a whole block when you find one, no pool fee | people who run a node |

`POOL` looks like `ID@HOST:PORT`. The miner checks the pool's fee and payouts before it works on a
block, and stops if the pool changes who gets paid. Pools see which wallet they pay, not your
internet address.

## Use less of the computer

**It uses the whole computer unless you limit it.** Keep an eye on the heat, above all on a laptop.

    -t 4               use 4 processor threads (0 for none)
    --no-gpu           don't use graphics cards
    --card NAME        use only this card (--list-cards shows them)
    -a 0               only RandomX (1 Argon2id, 2 Autolykos)
    --intensity 50     mine half of the time
    --max-temp 85      slow down above 85 °C (Linux)

## Other options

    -d DIR             pay the wallet in DIR
    --node-dir DIR     use the node started with --datadir DIR
    --max-fee 3        highest pool fee to accept, in percent
    --accept-terms     accept changed pool terms

Graphics card mining needs about 2.5 GB of card memory. It has been tested on one NVIDIA card,
not on AMD.

## Report a problem

Open an [issue](https://github.com/Frith-coin/frith-miner/issues). Say what you did, what happened and
which system you use. Never post your secret words, your password, `wallet.key` or a `.seed`
file. Report security problems privately, on the
[Security](https://github.com/Frith-coin/frith-miner/security) tab.

## Build

```sh
cargo build --release --locked
```

Windows needs GCC on `PATH`. Linux needs a C compiler, pkg-config and `libssl-dev`. Shared
code and documents are in [frith-node](https://github.com/Frith-coin/frith-node).

## License

MIT. [Credits](CREDITS.md), [third-party licenses](THIRD_PARTY_LICENSES.txt).
