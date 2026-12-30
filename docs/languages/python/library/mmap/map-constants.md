# mmap --- Memory-mapped file support: MAP_* constants

**`MAP_SHARED`**

          MAP_PRIVATE
          MAP_32BIT
          MAP_ALIGNED_SUPER
          MAP_ANON
          MAP_ANONYMOUS
          MAP_CONCEAL
          MAP_DENYWRITE
          MAP_EXECUTABLE
          MAP_HASSEMAPHORE
          MAP_JIT
          MAP_NOCACHE
          MAP_NOEXTEND
          MAP_NORESERVE
          MAP_POPULATE
          MAP_RESILIENT_CODESIGN
          MAP_RESILIENT_MEDIA
          MAP_STACK
          MAP_TPRO
          MAP_TRANSLATED_ALLOW_EXECUTE
          MAP_UNIX03

    These are the various flags that can be passed to `mmap.mmap`.  `MAP_ALIGNED_SUPER`
    is only available at FreeBSD and `MAP_CONCEAL` is only available at OpenBSD.  Note
    that some options might not be present on some systems.

    Changed in version 3.10
       Added `MAP_POPULATE` constant.

    New in version 3.11
       Added `MAP_STACK` constant.

    New in version 3.12
       Added `MAP_ALIGNED_SUPER` and `MAP_CONCEAL` constants.

    New in version 3.13
       Added `MAP_32BIT`, `MAP_HASSEMAPHORE`, `MAP_JIT`,
       `MAP_NOCACHE`, `MAP_NOEXTEND`, `MAP_NORESERVE`,
       `MAP_RESILIENT_CODESIGN`, `MAP_RESILIENT_MEDIA`,
       `MAP_TPRO`, `MAP_TRANSLATED_ALLOW_EXECUTE`, and
       `MAP_UNIX03` constants.

---
Source: Python documentation, https://docs.python.org/3/library/mmap.html. Licence: PSF License 2, examples 0BSD.
