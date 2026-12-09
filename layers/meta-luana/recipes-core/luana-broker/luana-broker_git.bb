SUMMARY = "Luana — the broker and the Rust libraries it is made of"
DESCRIPTION = "The broker daemon (permissions, system operations, installation of .pak \
               packages, audit log) and the crates it uses, built from this repository's \
               Cargo workspace (D-082). On a development image the tests of the workspace \
               are installed too, to be run inside the system (D-083)."
HOMEPAGE = "https://github.com/adrianptr/luana"
LICENSE = "GPL-3.0-only"
LIC_FILES_CHKSUM = "file://${COMMON_LICENSE_DIR}/GPL-3.0-only;md5=c79ff39f19dfec6d293b95dea7b07891"

# The crates are listed from Cargo.lock; refresh the file with
#   bitbake -c update_crates luana-broker
require luana-broker-crates.inc

# The source is this repository, at the tip of the branch being built: what is built is
# what is committed. LUANA_ROOT and LUANA_BRANCH come from the layer and from tools/build.sh.
PV = "1.0+git"
SRC_URI += "git://${LUANA_ROOT};protocol=file;branch=${LUANA_BRANCH}"
SRC_URI += "\
    file://luana-broker.service \
    file://luana.slice \
"
# The tip of the branch being built, on purpose: development builds use what was just
# committed. A release pins a revision (Phase 8).
# nooelint: oelint.vars.autorev
SRCREV = "${AUTOREV}"

inherit cargo ptest-cargo cargo-update-recipe-crates systemd features_check

# The tests are built only where PTEST_ENABLED is 1: development images (kas/dev.yml).
do_install:append() {
    # A daemon, not a command for users: out of the PATH
    install -d ${D}${libexecdir}/luana
    mv ${D}${bindir}/luana-broker ${D}${libexecdir}/luana/
    rmdir --ignore-fail-on-non-empty ${D}${bindir}

    install -d ${D}${systemd_system_unitdir}
    install -m 0644 ${UNPACKDIR}/luana.slice ${D}${systemd_system_unitdir}/
    install -m 0644 ${UNPACKDIR}/luana-broker.service ${D}${systemd_system_unitdir}/
}

SYSTEMD_SERVICE:${PN} = "luana-broker.service"

FILES:${PN} += "\
    ${libexecdir}/luana \
    ${systemd_system_unitdir}/luana.slice \
"

REQUIRED_DISTRO_FEATURES = "systemd"
