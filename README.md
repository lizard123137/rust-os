# rust-os

**Work in Progress**

This project is an operating system written in rust. Currently the implemented functionality is very limited.

The code is heavily based on [this blog](https://os.phil-opp.com/minimal-rust-kernel/). It's a great resource for learning OS development in `rust` and I highly recommend reading through it.

### Running the OS
To run the operating system in `QEMU` simply run:
``` shell
cargo run
```

### Creating the disk
The disk that the system uses is a simple file passed to `QEMU`. You can create it with `dd` using:
``` shell
# Warning: be careful using dd, since it can overwrite files
dd if=/dev/zero of=disk.img bs=1M count=10
```