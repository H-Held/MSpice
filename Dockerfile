# SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
# Copyright 2026 The LoHuWiKa Authors
#
# LoHuWiKa command line tool as a container (LoHuWiKa#056, docs/ci.md):
#   docker build -t lohuwika .
#   docker run --rm -v "$PWD:/w" -w /w lohuwika run rc.cir
# Add --user "$(id -u):$(id -g)" so that files written to /w belong to you.
FROM rust:1.100.0-slim-bookworm AS build
WORKDIR /src
COPY . .
RUN cargo build --release --locked -p lohuwika-cli

FROM debian:bookworm-slim
COPY --from=build /src/target/release/lohuwika /usr/local/bin/lohuwika
COPY LICENSE NOTICE THIRD_PARTY.md /usr/share/doc/lohuwika/
ENTRYPOINT ["lohuwika"]
CMD ["--help"]
