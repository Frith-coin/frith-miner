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
Frith miner 0.1.4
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

## Frith Pool

A pool run by the maker of Frith. Its fee is 0% for shared and solo mining. You don't have to use it:
anyone can run a pool, and every pool follows the same rules.

Its site shows the pool's speed, blocks and payouts, and your own once you enter your address. It can
also make a ready mining file for you. Open it in
[Tor Browser](https://www.torproject.org/download/); other browsers can't reach it:

    http://frip6qcrcuhfnajjywwababwy7puacccdcrmzbzvqjjpw5ezukzofzqd.onion

Shared pool:

    5929aad9b0e041e4c07d3c1d0463c310ab0e168263afdeb8eea0812e2b9266b2e58b1d67d351130666deb422b7fa616e@fripd7xunaw7t4td2icisnqnnksdr426yml7i444ytk7jkfuhph3jgid.onion:18555

Solo pool:

    3f42569adac4604706597100cf21250a08c627ce6205cc4506081562c432db17f7007ee1c916d0d2f4b8d674cb37c8ac@frisq3vdrxnb5ftk6a5l43rscxbndjozif4grpobttc2i4srj3d4xpyd.onion:18555

Put one of them after `-o`, on the same line.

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

## Faster RandomX on Windows

RandomX runs faster when Windows keeps its memory in large pages, which your account has to be allowed
to use. Open PowerShell as administrator in the miner's folder, run this once, then sign out and in:

    .\frith-miner --large-pages

Without it the miner does the same work, only slower. Linux needs nothing.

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
