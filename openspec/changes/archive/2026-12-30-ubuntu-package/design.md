# Design: Ubuntu Package

- **Same program as in the archive.** `packaging/debian/build.sh` packs the program that cargo-dist built on Ubuntu 22.04, so
  there is no other build, and users of both get the same file. The RPM needs its own build, because it is made on Fedora
- **Dependencies.** `dpkg-shlibdeps` finds the linked libraries and the lowest version of libc. The program loads the others
  while running, so the script lists them. The test installs only the required ones, and shows whether they are enough
- **Version.** `1.0.0-alpha4` becomes `1.0.0~alpha4-1`, because `~` sorts before the final version. The name of the file keeps
  `-`, because GitHub changes `~`
- **No tool for packaging.** `cargo-deb` would be another tool to pin, and expects to build the program itself
- **No package repository.** It would need a signing key and a server. Users install new versions by hand, as with the RPM
