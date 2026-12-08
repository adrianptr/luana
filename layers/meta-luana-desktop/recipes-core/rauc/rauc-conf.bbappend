# RAUC configuration for the desktop and certificate of the CA that verifies updates
# (D-026). The certificate is NOT in the repository: it is taken from the key directory
# given by LUANA_KEYS (see kas/base.yml and tools/gen-dev-keys.sh).
FILESEXTRAPATHS:prepend:luana-amd64 := "${THISDIR}/files:${LUANA_KEYS}:"
RAUC_KEYRING_FILE:luana-amd64 = "ca.cert.pem"

python do_fetch:prepend:luana-amd64() {
    keys = d.getVar('LUANA_KEYS') or ''
    if not keys or not os.path.isfile(os.path.join(keys, 'ca.cert.pem')):
        bb.fatal("CA certificate not found. Set LUANA_KEYS to the key directory; "
                 "for development, create the keys with tools/gen-dev-keys.sh")
}

# Boot attempts (D-058): after rauc-mark-good confirms the booted slot, give it its 3
# attempts back in grubenv (luana-grub.cfg)
SRC_URI:append:luana-amd64 = " \
    file://10-boot-attempts.conf \
    file://luana-boot-attempts \
"

do_install:append:luana-amd64() {
    install -d ${D}${nonarch_libdir}/luana
    install -m 0755 ${UNPACKDIR}/luana-boot-attempts ${D}${nonarch_libdir}/luana/
    install -d ${D}${systemd_system_unitdir}/rauc-mark-good.service.d
    install -m 0644 ${UNPACKDIR}/10-boot-attempts.conf \
        ${D}${systemd_system_unitdir}/rauc-mark-good.service.d/
}

FILES:${PN}:append:luana-amd64 = " \
    ${nonarch_libdir}/luana \
    ${systemd_system_unitdir}/rauc-mark-good.service.d \
"
#   grub-editenv  writes the boot attempts into grubenv
RDEPENDS:${PN}:append:luana-amd64 = " grub-editenv"
