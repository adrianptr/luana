# No GRUB package in the system slot (D-048). GRUB on the EFI partition is written by
# wic from GRUB's deployed files (WKS_FILE_DEPENDS still builds them); in the slot,
# grub-efi only added an unused /boot/EFI/BOOT with its grub.cfg, GRUB's modules and
# tools. RAUC pulls in grub-editenv, the only GRUB tool it needs (D-026).
RDEPENDS:${PN}:remove:luana-amd64 = "${EFI_PROVIDER}"
