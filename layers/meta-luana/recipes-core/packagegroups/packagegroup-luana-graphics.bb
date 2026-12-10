SUMMARY = "Luana — graphics libraries: EGL, OpenGL ES, GBM and the Mesa drivers"
DESCRIPTION = "What WPE WebKit and the compositor draw with (D-050, D-051): EGL and OpenGL \
               ES 2/3 from Mesa, GBM to allocate the buffers, and the Mesa drivers for \
               Intel, AMD, NVIDIA (nouveau) and virtual GPUs, with llvmpipe on the CPU as \
               the fallback for what needs OpenGL when there is no usable GPU."
HOMEPAGE = "https://github.com/adrianptr/luana"
LICENSE = "GPL-3.0-only"

# Not "all" architectures: libgbm is renamed by the build (libgbm1), and an allarch group
# cannot depend on a package that changes its name
PACKAGE_ARCH = "${MACHINE_ARCH}"
inherit packagegroup

RDEPENDS:${PN} = "\
    libegl \
    libgbm \
    libgles2 \
    libgles3 \
    mesa-megadriver \
"
