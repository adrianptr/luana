# Only eglinfo and es2_info are used (dev image, Phase 2): they need EGL and DRM, not X11.
# The recipe asks for the x11 distribution feature, which Luana does not have (R-03), but
# its default build options already leave X11 out.
REQUIRED_DISTRO_FEATURES = "opengl"
