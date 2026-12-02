# Origin of `tests/gnu_gawk_testsuite`

The files in `tests/gnu_gawk_testsuite/` are the official GNU awk 5.4.2 test/ directory
from GNU awk (gawk) 5.4.2, copied from the official tarball and not
modified.

- Upstream package: GNU awk (gawk)
- Version: 5.4.2
- Released: 16 November 2026
- Official download directory: <https://ftp.gnu.org/gnu/gawk/>
- Tarball: <https://ftp.gnu.org/gnu/gawk/gawk-5.4.2.tar.xz>
- SHA-256: `b95e4909533b5f988c6b5e5539b3b3ddf76e7d7df02ca2e5b5b7d6f62db78e6a`
- License of the imported tests: GNU GPL version 3, same as the upstream
  package (see the upstream COPYING in the tarball).

NEWS has no calendar date for 5.4.2; the date is the official tarball timestamp on ftp.gnu.org (16 November 2026, 00:34 CST / America/Chicago).
The SHA-256 was computed from the official tarball downloaded from
ftp.gnu.org. `tests/run_gnu_testsuite.sh` runs this suite against this
project's `gawk` binary. It does not modify the imported files.

Custom automake suite: about 663 named tests in Makefile.am groups (BASIC, UNIX, GAWK_EXT, and others). 643 .awk files and 692 .ok expected-output files. The INET and SHLIB groups need extra facilities and may be skipped by the runner with a recorded skip.
