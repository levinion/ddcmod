# ddcmod

ddcmod can read/write the monitor propertities by ddc protocol.

ddcmod depends on `ddcutil` to detect the i2c device, so it's not a complete alternative of ddcutil. But it works much faster than ddcutil if `ddcmod --init` was executed.

## Installation

You could build it from source with `cargo`:

```
git clone https://github.com/levinion/ddcmod.git
cargo install --path .
```

Or:

```
cargo install --git https://github.com/levinion/ddcmod --force
```

## Usage

The proper way of using ddcmod is below:

1. call `ddcmod --init` when the system starts.
2. use `ddcmod <feature_code>` to get a property or `ddcmod <feature_code> <value>` to set.

For example, `ddcmod 16 50` will set the monitor's brightness to 50%.

If you don't like to use ddcutil to detect the i2c, you could also use the `--bus <bus number>` to manual set the i2c number.
