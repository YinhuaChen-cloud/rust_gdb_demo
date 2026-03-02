# Rust + GN + Ninja demo (for rust-gdb)

## Build

```bash
gn gen out
ninja -C out rust_gdb_demo
```

Binary output:

- `out/rust_gdb_demo`

## Run

```bash
./out/rust_gdb_demo
```

## Debug with rust-gdb

```bash
rust-gdb ./out/rust_gdb_demo
```

Useful gdb commands:

```gdb
break main
break generate_users
run
next
step
print users
info locals
bt
continue
```
