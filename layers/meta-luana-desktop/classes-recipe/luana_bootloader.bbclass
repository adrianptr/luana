# Luana — GRUB files of the disk image and of the update bundle (step 4e, R-26, D-059,
# D-069).
#
# do_luana_bootloader builds <IMAGE_LINK_NAME>.bootloader/, everything GRUB needs, in
# the same layout for the first installation and for updates:
#   EFI/BOOT/bootx64.efi       GRUB for UEFI (grub-efi, modules in GRUB_BUILDIN)
#   EFI/BOOT/grub.cfg          boot menu (files/wic/luana-grub.cfg)
#   EFI/BOOT/themes/luana/     menu theme and fonts (luana-grub-theme, D-060)
#   bios/core.img, bios/boot.img
#                              GRUB for BIOS: core.img for the bios_grub partition,
#                              boot.img for the protective MBR
#   luana-bios-boot            the script that writes bios/ to a disk
# wic writes the EFI files to the disk image (EFI_PROVIDER, the menu given to its
# "bootloader --configfile" line, IMAGE_EFI_BOOT_FILES for the theme), then the
# IMAGE_CMD:wic append below writes bios/ with luana-bios-boot. The update bundle
# carries the directory, and its hook writes to the PC what differs (luana-bundle).
#
# The menu reads the slots' boot files (D-048). An update can be rolled back, so the
# GRUB it installs must also boot the slot it leaves: grub.cfg names the format of the
# boot files it reads ("# Slot boot files format: N"), which must be the
# LUANA_SLOT_BOOT_FORMAT of luana_slot_boot; the hook checks it again on the PC.

LUANA_BIOS_BOOT_SCRIPT = "${LUANA_DESKTOP_LAYERDIR}/files/bios/luana-bios-boot"
LUANA_GRUB_CFG = "${LUANA_DESKTOP_LAYERDIR}/files/wic/luana-grub.cfg"

# Modules built into core.img: BIOS disks, GPT, FAT (the EFI partition), the menu
# language and the commands used by luana-grub.cfg on BIOS (load_env/save_env,
# linux/initrd, tests, echo), and the graphical menu with its theme (fonts, PNG images,
# step 5b, D-060) on the BIOS's VESA video modes (vbe; not all_video, whose drivers for
# QEMU's video cards bypass the firmware). Nothing is loaded from disk: the EFI partition
# has no i386-pc module directory.
# Windows on another disk (D-074): part_msdos for the partitions of a BIOS Windows, ntfs
# to see its /bootmgr, regexp to take the disk and the partition out of the path, chain
# to start the partition's boot sector and drivemap to make that disk the first one.
LUANA_BIOS_GRUB_MODULES = "\
    biosdisk part_gpt fat normal configfile echo test loadenv linux minicmd search \
    font gfxterm gfxterm_background gfxmenu png vbe \
    part_msdos ntfs regexp chain drivemap \
"
# grub.cfg and grubenv on the EFI partition, the second partition of the boot disk
# (empty device name: the disk the BIOS booted from)
LUANA_BIOS_GRUB_PREFIX = "(,gpt2)/EFI/BOOT"

# Only for images written to a disk (not, e.g., the initramfs)
# nooelint: oelint.task.noanonpython
python __anonymous() {
    if 'wic' in d.getVar('IMAGE_FSTYPES').split():
        bb.build.addtask('do_luana_bootloader', 'do_image_wic do_image_complete',
                         'do_image', d)
}

do_luana_bootloader[depends] += "\
    ${EFI_PROVIDER}:do_deploy \
    grub-native:do_populate_sysroot \
    luana-grub-theme:do_deploy \
"
do_luana_bootloader[file-checksums] += "\
    ${LUANA_BIOS_BOOT_SCRIPT}:True \
    ${LUANA_GRUB_CFG}:True \
"
do_luana_bootloader[cleandirs] = "${IMGDEPLOYDIR}/${IMAGE_LINK_NAME}.bootloader"

python do_luana_bootloader() {
    import os
    import re
    import shutil
    import subprocess

    deploy = d.getVar('DEPLOY_DIR_IMAGE')
    out = os.path.join(d.getVar('IMGDEPLOYDIR'), d.getVar('IMAGE_LINK_NAME') + '.bootloader')
    efi_boot = os.path.join(out, 'EFI', 'BOOT')
    bios = os.path.join(out, 'bios')
    os.makedirs(efi_boot)
    os.makedirs(bios)

    # The menu must read the boot files that this build writes (see the header)
    grub_cfg = d.getVar('LUANA_GRUB_CFG')
    with open(grub_cfg) as f:
        found = re.search(r'^# Slot boot files format: (\S+)$', f.read(), re.MULTILINE)
    expected = d.getVar('LUANA_SLOT_BOOT_FORMAT')
    if not found or found.group(1) != expected:
        bb.fatal('%s must read slot boot files format %s (luana_slot_boot)'
                 % (grub_cfg, expected))

    shutil.copyfile(os.path.join(deploy, 'grub-efi-boot%s.efi' % d.getVar('EFI_ARCH')),
                    os.path.join(efi_boot, 'boot%s.efi' % d.getVar('EFI_ARCH')))
    shutil.copyfile(grub_cfg, os.path.join(efi_boot, 'grub.cfg'))
    shutil.copytree(os.path.join(deploy, 'luana', 'grub-theme'),
                    os.path.join(efi_boot, 'themes', 'luana'))

    grub_dir = os.path.join(d.getVar('STAGING_LIBDIR_NATIVE'), 'grub', 'i386-pc')
    cmd = ['grub-mkimage', '-O', 'i386-pc', '-d', grub_dir,
           '-p', d.getVar('LUANA_BIOS_GRUB_PREFIX'),
           '-o', os.path.join(bios, 'core.img')] + d.getVar('LUANA_BIOS_GRUB_MODULES').split()
    result = subprocess.run(cmd, capture_output=True, text=True,
                            env=dict(os.environ, PATH=d.getVar('PATH')))
    if result.returncode != 0:
        bb.fatal('grub-mkimage failed:\n%s%s' % (result.stdout, result.stderr))
    shutil.copyfile(os.path.join(grub_dir, 'boot.img'), os.path.join(bios, 'boot.img'))

    shutil.copyfile(d.getVar('LUANA_BIOS_BOOT_SCRIPT'), os.path.join(out, 'luana-bios-boot'))
}
do_luana_bootloader[doc] = "Build GRUB's files for the disk image and the update bundle"

IMAGE_CMD:wic:append() {
    sh "${LUANA_BIOS_BOOT_SCRIPT}" image "$out.wic" \
        "${IMGDEPLOYDIR}/${IMAGE_LINK_NAME}.bootloader/bios"
}
