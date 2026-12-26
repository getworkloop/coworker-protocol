# Disposable rehearsal only. Build from git archive, never a running graph.
FROM rust:1.95.0-bookworm@sha256:6258907abe69656e41cd992e0b705cdcfabcbbe3db374f92ed2d47121282d4a1
WORKDIR /src
RUN curl -fsSL https://registry.npmjs.org/@deno/linux-arm64-glibc/-/linux-arm64-glibc-2.9.0.tgz -o /tmp/deno.tgz && \
    tar xzf /tmp/deno.tgz -C /usr/local/bin --strip-components=1 package/deno && \
    echo 'a4df43dc2cf816a35142da30f3e58b5c660a65ce7f0cd0f9c3fecdb4ee724ce9  /usr/local/bin/deno' | sha256sum -c -
COPY . .
RUN deno cache --frozen --lock=projects/teamworkloop/adoption.lock projects/teamworkloop/io.ts projects/teamworkloop/test_existing_graph.ts projects/teamworkloop/fake_codex.ts
RUN cargo build --locked --manifest-path projects/rbel-log/Cargo.toml --target-dir projects/rbel-log/target --config 'profile.dev.package.rbel-host.opt-level=3'
CMD ["deno","run","-A","projects/teamworkloop/test_existing_graph.ts"]
