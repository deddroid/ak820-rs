# HID-BPF fix: F13-F24 on the wired AK820 Pro (Linux)

Keys remapped to **F13-F24** do nothing on Linux when the AK820 Pro is plugged in
by cable: `wev`, `evtest` and key-testing websites see no event at all.

The firmware does send them (HID usages `0x68`-`0x73`), but the wired boot
keyboard interface (`0C45:8009`, interface 0) declares its key array as
`Usage Maximum (0x65)`, and the kernel drops every usage above the declared
maximum. The 2.4G receiver (`0C45:FEFE`) and Bluetooth declare `0xFF` and work as is.

`0010-Ajazz__AK820-Pro.bpf.c` is a [HID-BPF](https://docs.kernel.org/hid/hid-bpf.html)
report descriptor fixup that changes that single byte (`2A 65 00` -> `2A FF 00`),
only on a 65-byte descriptor that matches exactly. Nothing is written to the keyboard.

## Install

Needs a kernel with HID-BPF (6.11+) and [udev-hid-bpf](https://gitlab.freedesktop.org/libevdev/udev-hid-bpf)
(Arch: `pacman -S udev-hid-bpf`). From the repository root:

```sh
./install.sh --hid-bpf
```

This runs `udev-hid-bpf install` on the prebuilt `0010-Ajazz__AK820-Pro.bpf.o`, which
copies it to `/etc/udev-hid-bpf/` and adds a udev rule, so it is loaded every time
the keyboard is plugged in.

`./install.sh --uninstall` removes it again (with the rest of ak820), or by hand:

```sh
sudo rm /etc/udev-hid-bpf/0010-Ajazz__AK820-Pro.bpf.o /etc/udev/rules.d/99-hid-bpf-0010-Ajazz__AK820-Pro.rules
```

then unplug and replug the keyboard.

Check it works: `xxd -p /sys/bus/hid/devices/0003:0C45:8009.*/report_descriptor`
should show `2aff00` instead of `2a6500` for the first (65-byte) interface.

## Desktop notes

xkb names F13 `XF86Tools`, F14-F18 `XF86Launch5`-`9` and F21-F23
`XF86TouchpadToggle`/`On`/`Off`. KDE opens System Settings on `XF86Tools` and
desktops toggle the touchpad on F21-F23, so unbind those first if you use them.

## Rebuild

The `.bpf.o` is CO-RE and does not depend on the running kernel. To rebuild it you
need clang, libbpf headers and the headers from udev-hid-bpf's `src/bpf/`:

```sh
git clone --depth 1 https://gitlab.freedesktop.org/libevdev/udev-hid-bpf.git /tmp/udev-hid-bpf
clang -target bpf -O2 -g -D__TARGET_ARCH_x86 -I /tmp/udev-hid-bpf/src/bpf \
      -c 0010-Ajazz__AK820-Pro.bpf.c -o 0010-Ajazz__AK820-Pro.bpf.o
llvm-strip -g 0010-Ajazz__AK820-Pro.bpf.o
```

## License

`0010-Ajazz__AK820-Pro.bpf.c` is dual-licensed GPL-2.0 OR MIT: the kernel only
loads HID-BPF programs with a GPL-compatible license, and MIT matches the rest of
this project. The upstream udev-hid-bpf copy of this fix is GPL-2.0 only.
