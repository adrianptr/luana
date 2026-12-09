SUMMARY = "Luana desktop — compressed swap in RAM"
DESCRIPTION = "Swap on a zram device, set up at every boot (luana-zram), and the kernel \
               settings that go with it. It holds the memory of apps that were frozen \
               and is never written to a disk (D-063, D-070)."
HOMEPAGE = "https://github.com/adrianptr/luana"
LICENSE = "GPL-3.0-only"
LIC_FILES_CHKSUM = "file://${COMMON_LICENSE_DIR}/GPL-3.0-only;md5=c79ff39f19dfec6d293b95dea7b07891"

inherit systemd allarch features_check

SRC_URI = "\
    file://60-luana-memory.conf \
    file://luana-zram \
    file://luana-zram.service \
"
S = "${UNPACKDIR}"

do_install() {
    install -d ${D}${nonarch_libdir}/luana
    install -m 0755 ${UNPACKDIR}/luana-zram ${D}${nonarch_libdir}/luana/

    install -d ${D}${systemd_system_unitdir}
    install -m 0644 ${UNPACKDIR}/luana-zram.service ${D}${systemd_system_unitdir}/

    install -d ${D}${nonarch_libdir}/sysctl.d
    install -m 0644 ${UNPACKDIR}/60-luana-memory.conf ${D}${nonarch_libdir}/sysctl.d/
}

SYSTEMD_SERVICE:${PN} = "luana-zram.service"

FILES:${PN} += "\
    ${nonarch_libdir}/luana \
    ${nonarch_libdir}/sysctl.d \
"

# busybox          sh and awk of luana-zram
# util-linux-*     mkswap, swapon and swapoff (the BusyBox versions are not installed)
# systemd          systemd-sysctl, which applies the settings
RDEPENDS:${PN} = "busybox systemd util-linux-mkswap util-linux-swapon util-linux-swapoff"
REQUIRED_DISTRO_FEATURES = "systemd"
