# omikuji-companions

small programs that [Omikuji](https://github.com/omikuji-launcher/omikuji) runs together with some games

| | |
|---|---|
| `stovepipe` | signs in to STOVE and starts its games without the STOVE client |
| `sailpipe` | signs in to Level Infinite and starts NIKKE without its launcher |
| `shmwrap` | starts a program with a named shared memory block (Silver Palace) |
| [`hsrfps`](companions/Others/hsrfps/README.md) | sets Honkai: Star Rail's frame cap to 120 |
| [`stepministrator`](companions/Others/stepministrator/README.md) | starts Arknights: Endfield without its launcher |

Omikuji downloads them from the releases and picks them by file name so every release has all of them

## Building

the Rust ones need `mingw-w64` and the `x86_64-pc-windows-gnu` target:

```sh
cd companions/Rust
cargo build --release
```

the ones in `companions/Others` only need `mingw-w64`:

```sh
make -C companions/Others/hsrfps
```

## Credits

- `shmwrap` is based on catgirl's work, thanks catgirl :3
- the windows use [Zen Maru Gothic Font](https://github.com/googlefonts/zen-marugothic), [OFL](companions/Rust/gui/fonts/OFL.txt)

## License

GPL-3.0.
