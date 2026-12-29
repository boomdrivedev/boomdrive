# The two images of a pool on AWS CodeBuild. `run` holds git and sluice, for the
# run machine. `tools` holds timber too, for the sign and the release machine.
# README.md gives the commands. An image is made for one processor at a time:
# TARGETARCH, which docker gives from --platform, picks the base and the archives.

# AWS's own base for each processor, which CodeBuild keeps on its machines, so
# a build starts soonest on it. It holds git.
FROM public.ecr.aws/codebuild/amazonlinux-x86_64-standard:5.0@sha256:832e61b6ad0ba56e58978bae4e7024b80d76e34229279f6f46aaa2b1c4e9a309 AS base-amd64
FROM public.ecr.aws/codebuild/amazonlinux-aarch64-standard:3.0@sha256:463b4cf06b59eac2bca842120fae916a414bbdfbf056c93544d21a427395b345 AS base-arm64

FROM base-${TARGETARCH} AS run
ARG TARGETARCH
# With no default, so whoever makes an image says which sluice it holds. Each
# SHA-256 is of the archive for this image's processor.
ARG SLUICE_VERSION
ARG SLUICE_SHA256
RUN set -eu; \
    : "${SLUICE_VERSION:?name the version of sluice}" "${SLUICE_SHA256:?name the SHA-256 of its archive}"; \
    case "$TARGETARCH" in amd64) processor=x86_64 ;; arm64) processor=aarch64 ;; *) exit 1 ;; esac; \
    archive=$(mktemp); \
    curl -fsSL --proto '=https' --proto-redir '=https' -o "$archive" \
      "https://github.com/boomdrivedev/sluice/releases/download/v${SLUICE_VERSION}/sluice-${processor}-linux.tar.gz"; \
    echo "${SLUICE_SHA256}  ${archive}" | sha256sum --check --strict -; \
    tar -xzf "$archive" --no-same-owner -C /usr/local/bin; \
    rm "$archive"; \
    git --version; \
    sluice --version

FROM run AS tools
ARG TARGETARCH
ARG TIMBER_VERSION
ARG TIMBER_SHA256
RUN set -eu; \
    : "${TIMBER_VERSION:?name the version of timber}" "${TIMBER_SHA256:?name the SHA-256 of its archive}"; \
    case "$TARGETARCH" in amd64) processor=x86_64 ;; arm64) processor=aarch64 ;; *) exit 1 ;; esac; \
    archive=$(mktemp); \
    curl -fsSL --proto '=https' --proto-redir '=https' -o "$archive" \
      "https://github.com/boomdrivedev/timber/releases/download/v${TIMBER_VERSION}/timber-${processor}-linux.tar.gz"; \
    echo "${TIMBER_SHA256}  ${archive}" | sha256sum --check --strict -; \
    tar -xzf "$archive" --no-same-owner -C /usr/local/bin; \
    rm "$archive"; \
    timber --version
