"""The `browserharbor` command: the Rust command line, compiled into this package."""

import sys

from browserharbor_rs._browserharbor_rs import cli_main


def main() -> None:
    """Run the command line with `sys.argv` and exit with its exit code."""
    try:
        code = cli_main(sys.argv)
    except KeyboardInterrupt:
        code = 130
    sys.exit(code)


if __name__ == "__main__":
    main()
