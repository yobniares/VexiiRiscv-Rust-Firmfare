# Rust firmware for VexiiRiscv bare-metal RISC-V

This is template rust firmware for SoC based on [VexiiRiscv](https://github.com/SpinalHDL/VexiiRiscv) for FPGAs (MicroSoc in my case).

### Hardware
Testesd it on Gowin GW1NR-9 (SiPeed Tang Nano 9) with RISC-V RAM on BSRAM blocks, works just fine. 

The command I used for a generation is 
```shell
sbt 'runMain vexiiriscv.soc.micro.MicroSocGen --ram-bytes=32768 --system-frequency=33000000 --demo-peripheral leds=6,buttons=1 --with-rvm --with-rvc'
```

So, the target architecture in my case is riscv32imc-unknown-none-elf, 32 bits, with integer multiplitation and division, with compressed instructions.

### Requirements

For build:
- Rust 1.96.0 edition 2021 (because of svd2rust)
- VS Code - for convenient use of launch and task scripts
- RISC-V GNU Toolchain (riscv64-unknown-elf) - for compiling (maybe) and debugging

For debugging:
- OpenOCD (generic)
- FT2232HL external JTAG programmer (in my case)
- VS Code extensions: marus25.cortex-debug, eclipse-cdt.peripheral-inspector (cortex-debug peripheral viewer didn't work for some reason)

### Setting up

I do not remember the whole process, i've just scrolled my powerchell history and only found the following:
```
rustup component add llvm-tools
cargo install --locked cargo-binutils --vers 0.3.3
cargo install --locked probe-rs-tools --vers '^0.24'    
cargo install svd2rust  
```

The rest of the operations are already in `tasks.json`, they should work both on Windows and on Linux.

If you're using another programmer or do tunneling - change the openocd configurations in `vexiiriscv_jtag.tcl` and `vexriscv.cfg` accordingly, there are some [examples](https://github.com/SpinalHDL/VexiiRiscv/tree/dev/src/main/tcl/openocd) on the VexiiRiscv repo.

### Usage

The communication with hardware is performed via [svd2rust](https://docs.rs/svd2rust/latest/svd2rust/) utility, it allows to parse the [CMSIS System View Description](https://open-cmsis-pack.github.io/svd-spec/main/index.html) files to create an actual rust library. So you need to configure the .svd file first. 
I did set up scripts in the VexiiRiscv projects that generate these files with Scala ([here is proposal](https://github.com/SpinalHDL/SpinalHDL/issues/1936)), but i didn't publish it yet. With the mentioned sbt command you can just copy `soc_example.svd` as `soc.svd` and it'll work just fine.

Run the tasks in order with Ctrl+Shift+P -> Tasks: Run Task:
- svd2rust: generate
- svd2rust: docs (to get a web docs for all your peripherals)
- cargo: build (or build release, debug weights 18 kB while release only 1 kB for blinky)

In the end you should get a firmware elf file at `target/riscv32imc-unknown-none-elf/debug/rust_firmware`.

Don't forget to replace the paths to the gdb and openocd.

Check the partition sizes with command
```shell
riscv64-unknown-elf-size  ./target/riscv32imc-unknown-none-elf/release/rust_firmware
```

Then connect your programmer, go to Run and Debug tab, select launch configuration (debug or)