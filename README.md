# frith-miner

Earns Frith with your processor and graphics cards. Not independently audited.

## Start

Download it from [Releases](https://github.com/Frith-coin/frith-miner/releases), unpack it and keep the
files together.

Make a wallet with `frith-wallet` first and copy its address. Then choose one:

    frith-miner -o POOL -w ADDRESS      mine for a pool
    frith-miner --node -w ADDRESS       mine alone, with frith-node running

`ADDRESS` is the long one that starts with `frith1`. Without `-w` the miner pays the wallet that
`frith-wallet` keeps on this computer. An exchange's address is refused, since an exchange can't tell
whose mining rewards it gets.

```
Frith miner 0.1.3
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

`POOL` looks like `ID@HOST:PORT`. `frith-sdk pools` lists the public ones. The miner checks the pool's
fee and payouts before it works on a block, and stops if the pool changes who gets paid. Pools see which wallet they pay, not your
internet address.

Anyone can give a pool any name, so go by its ID and take it from a source you trust. Nobody else can
answer under a pool's ID.

## What you mine with

| | Runs on | Memory |
|---|---|---|
| RandomX | processor | 2.3 GB, shared by all threads |
| Argon2id | processor | 64 MB for each thread |
| Autolykos v2 | graphics card | about 2.5 GB on the card |

All three build the same chain, and each has its own difficulty. The miner uses every one your
computer can run. Graphics card mining has been tested on one NVIDIA card, not on AMD.

## Your rewards

They go straight to the address you gave. A mined reward can be spent after 100 blocks. After a
while you have many small amounts, and one payment can spend two. The wallet joins them when you
make a larger payment.

## Use less of the computer

**It uses the whole computer unless you limit it.** Keep an eye on the heat, above all on a laptop.

    -t 4               use 4 processor threads (0 for none)
    --no-gpu           don't use graphics cards
    --card NAME        use only this card (--list-cards shows them)
    -a 0               only RandomX (1 Argon2id, 2 Autolykos, 02 RandomX and Autolykos)
    --intensity 50     mine half of the time
    --max-temp 85      slow down above 85 °C (Linux)

## Connection

The miner reaches its pool through Tor, with a second encryption inside that is made to withstand quantum
computers. If Tor can't be reached within a minute, it uses the bridges in `bridges.txt`. Add your own
there, one per line. Set `FRITH_TOR` to `bridges` to use nothing else.

## Other options

    -d DIR             keep the miner's own files in DIR, such as for a second miner
    --node-dir DIR     use the node started with --datadir DIR
    --max-fee 3        highest pool fee to accept, in percent
    --accept-terms     accept changed pool terms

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
