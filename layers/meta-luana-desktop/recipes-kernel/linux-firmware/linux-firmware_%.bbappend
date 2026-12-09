# Size budget of the image: NVIDIA firmware kept to the versions the kernel loads (D-041,
# D-071).

# nouveau tries the GSP firmware version 570.144 first and goes to 535.113.01 only when
# the 570.144 files are missing (nvkm_firmware_load in Linux 6.18, one list per chip in
# drivers/gpu/drm/nouveau/nvkm/subdev/gsp). linux-firmware ships both for Turing, Ampere
# and Ada; with 570.144 always present the older version is never read: 62 MB of 153 MB
# of the NVIDIA firmware. The files may be compressed (suffix after .bin), hence the *.
# The check below fails the build if the pattern matches nothing (a new linux-firmware
# release that renames the files), instead of silently keeping the size.
# nooelint: oelint.vars.noncoreoverride
do_install:append() {
    nvidia_dir=${D}${nonarch_base_libdir}/firmware/nvidia
    old_gsp=$(find "$nvidia_dir" -name '*-535.113.01.bin*')
    [ -n "$old_gsp" ] || bbfatal "no GSP 535.113.01 firmware found: update luana D-071"
    rm -f $old_gsp
    for new_gsp in "$nvidia_dir"/ga102/gsp/gsp-570.144.bin* \
                   "$nvidia_dir"/tu102/gsp/gsp-570.144.bin*; do
        [ -e "$new_gsp" ] || bbfatal "GSP 570.144 firmware missing: $new_gsp"
    done
}
