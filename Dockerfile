# SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
# Copyright 2026 The MSpice Authors
#
# MSpice command line tool as a container (MSpice#056, docs/ci.md):
#   docker build -t mspice .
#   docker run --rm -v "$PWD:/w" -w /w mspice run rc.cir
# Add --user "$(id -u):$(id -g)" so that files written to /w belong to you.
FROM rust:1.100.0-slim-bookworm AS build
WORKDIR /src
COPY . .
RUN cargo build --release --locked -p mspice-cli

FROM debian:bookworm-slim
COPY --from=build /src/target/release/mspice /usr/local/bin/mspice
COPY LICENSE NOTICE THIRD_PARTY.md /usr/share/doc/mspice/
ENTRYPOINT ["mspice"]
CMD ["--help"]
