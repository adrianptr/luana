SUMMARY = "WPE WebKit, built from the Luana fork"
DESCRIPTION = "The WebKit port for embedded devices, from our fork of WebKit (D-019): the \
               engine that runs every Luana app, web view and the browser (D-051). It draws \
               with OpenGL ES through EGL and hands its frames to the app host through \
               WPEPlatform (D-050, D-055)."
HOMEPAGE = "https://github.com/adrianptr/WebKit"
BUGTRACKER = "https://bugs.webkit.org/"
LICENSE = "BSD-2-Clause & LGPL-2.0-or-later"
LIC_FILES_CHKSUM = "file://Source/WebCore/LICENSE-LGPL-2.1;md5=a778a33ef338abbaf8b8a7c36b6eec80"

DEPENDS = "\
    bison-native \
    fontconfig \
    freetype \
    glib-2.0 \
    gperf-native \
    harfbuzz \
    harfbuzz-native \
    icu \
    jpeg \
    lcms \
    libepoxy \
    libgcrypt \
    libpng \
    libsoup \
    libtasn1 \
    libwebp \
    libxml2 \
    libxml2-native \
    libxslt \
    ninja-native \
    pcre \
    ruby-native \
    sqlite3 \
    unifdef-native \
    virtual/egl \
    virtual/libgles2 \
    zlib \
"

# Based on the recipe of the meta-webkit layer (Igalia, MIT), with the options that Luana
# uses: see the notes in MEMORY.md, D-019 and D-051.

# The fork, at the commit of the official release 2.54.4 (tag wpewebkit-2.54.4 of
# WebKit/WebKit). Our own changes will be commits of the fork (D-019); until there are any,
# the only patches are build fixes that upstream has not merged yet.
SRC_URI = "\
    git://github.com/adrianptr/WebKit.git;protocol=https;branch=webkitglib/2.54 \
    file://0001-bmalloc-libpas-avoid-C-stdatomic-in-C-build.patch \
    file://0002-accessibility-include-AXObjectCacheInlines-in-AXTextMarker.patch \
"
SRCREV = "eee64692bb843ec1a87d4a2f4b1dd5539a97a054"

inherit cmake features_check pkgconfig perlnative python3native

REQUIRED_DISTRO_FEATURES = "opengl wayland"

# What is built, and why (D-063: what is not built does not use memory or disk):
#   gbm, gpu-process   buffers as GPU memory (dmabuf) handed to the compositor (D-050)
#   jit, dfg-jit       JavaScript speed
#   wpe-platform       WPEPlatform, the API of the host's own platform (D-055)
#   remote-inspector   debugging of the apps from the development machine
# Not yet, to be decided when the apps need them: video, audio, media sources and codecs
# (GStreamer), accessibility (ATK), AVIF and JPEG XL images, WOFF2 fonts (no recipe yet),
# hyphenation, spell checking (Enchant) and speech synthesis. The sandbox of WebKit
# (bubblewrap) is left out because the app host isolates each app itself (D-005).
PACKAGECONFIG ??= "gbm gpu-process jit dfg-jit remote-inspector wpe-platform"

PACKAGECONFIG[dfg-jit] = "-DENABLE_DFG_JIT=ON,-DENABLE_DFG_JIT=OFF,"
PACKAGECONFIG[gbm] = "-DUSE_GBM=ON,-DUSE_GBM=OFF,libdrm virtual/libgbm"
PACKAGECONFIG[gpu-process] = "-DENABLE_GPU_PROCESS=ON,-DENABLE_GPU_PROCESS=OFF,"
PACKAGECONFIG[jit] = "-DENABLE_JIT=ON,-DENABLE_JIT=OFF,"
PACKAGECONFIG[remote-inspector] = "-DENABLE_REMOTE_INSPECTOR=ON,-DENABLE_REMOTE_INSPECTOR=OFF,"
PACKAGECONFIG[unified-builds] = "-DENABLE_UNIFIED_BUILDS=ON,-DENABLE_UNIFIED_BUILDS=OFF,"
PACKAGECONFIG[wpe-platform] = "-DENABLE_WPE_PLATFORM=ON,-DENABLE_WPE_PLATFORM=OFF,\
    libdrm libinput libxkbcommon udev wayland wayland-native wayland-protocols"

# No libwpe: WPEPlatform replaces the legacy API (D-055)
EXTRA_OECMAKE = "\
    -DPORT=WPE \
    -G Ninja \
    -DCMAKE_BUILD_TYPE=Release \
    -DENABLE_WPE_LEGACY_API=OFF \
    -DENABLE_DOCUMENTATION=OFF \
    -DENABLE_INTROSPECTION=OFF \
    -DENABLE_MINIBROWSER=OFF \
    -DENABLE_BUBBLEWRAP_SANDBOX=OFF \
    -DUSE_LIBBACKTRACE=OFF \
    -DUSE_SYSPROF_CAPTURE=OFF \
    -DUSE_ATK=OFF \
    -DUSE_AVIF=OFF \
    -DUSE_JPEGXL=OFF \
    -DUSE_WOFF2=OFF \
    -DUSE_LIBHYPHEN=OFF \
    -DUSE_GSTREAMER=OFF \
    -DENABLE_VIDEO=OFF \
    -DENABLE_WEB_AUDIO=OFF \
    -DENABLE_SPEECH_SYNTHESIS=OFF \
    -DENABLE_SPELLCHECK=OFF \
    -DENABLE_MEDIA_SOURCE=OFF \
    -DENABLE_MEDIA_STREAM=OFF \
    -DENABLE_MEDIA_RECORDER=OFF \
    -DENABLE_WEB_CODECS=OFF \
"
# If the SSE code compiles, assume that it runs: it cannot run here (cross build)
EXTRA_OECMAKE:append:x86 = " -DHAVE_SSE2_EXTENSIONS_EXITCODE=0"
# The JavaScript JIT is not supported on 32-bit x86
PACKAGECONFIG:remove:x86 = "jit dfg-jit"

export WK_USE_CCACHE = "NO"

# The debug information of WebKit is several GB: the build host keeps it out
FULL_OPTIMIZATION:remove = "-g"

LEAD_SONAME = "libWPEWebKit"

PACKAGES =+ "${PN}-web-inspector-plugin"
FILES:${PN}-web-inspector-plugin += "${datadir}/wpe-webkit-*/inspector.gresource"
FILES:${PN} += "${libdir}/wpe-webkit*/injected-bundle/libWPEInjectedBundle.so"
# nooelint: oelint.vars.insaneskip - the plugin is a resource bundle, not a library to link
INSANE_SKIP:${PN}-web-inspector-plugin = "dev-so"

RDEPENDS:${PN} += "libgles2"
RDEPENDS:${PN}-web-inspector-plugin += "shared-mime-info"
RRECOMMENDS:${PN} += "ca-certificates ttf-dejavu-sans ttf-dejavu-sans-mono ttf-dejavu-serif"
