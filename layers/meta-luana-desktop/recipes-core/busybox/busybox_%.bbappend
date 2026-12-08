# BusyBox options needed by the scripts that update GRUB on the PC (D-069).
FILESEXTRAPATHS:prepend := "${THISDIR}/files:"
SRC_URI:append:luana-amd64 = " file://dd-conv.cfg"
