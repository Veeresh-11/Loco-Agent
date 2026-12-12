#include <sys/mount.h>
#include <sys/stat.h>
#include <fcntl.h>
#include <inttypes.h>
#include <stdio.h>
#include <unistd.h>
#include <errno.h>
#include <stdlib.h>

static int inspect(const char *path) {
    int fd = open(path, O_RDONLY | O_CLOEXEC | O_DIRECTORY);
    if (fd < 0) {
        int error = errno;
        fprintf(stderr, "volume_identity path=%s open_error=%d\n", path, error);
        return -1;
    }

    struct stat st;
    struct statfs fs;
    if (fstat(fd, &st) != 0) {
        int error = errno;
        fprintf(stderr, "volume_identity path=%s fstat_error=%d\n", path, error);
        (void)close(fd);
        return -1;
    }
    if (fstatfs(fd, &fs) != 0) {
        int error = errno;
        fprintf(stderr, "volume_identity path=%s fstatfs_error=%d\n", path, error);
        (void)close(fd);
        return -1;
    }

    printf("volume_identity path=%s st_dev=%" PRIuMAX
           " st_ino=%" PRIuMAX " fsid=(%d,%d) fs_type=%s"
           " mount_on=%s mount_from=%s\n",
           path, (uintmax_t)st.st_dev, (uintmax_t)st.st_ino,
           fs.f_fsid.val[0], fs.f_fsid.val[1], fs.f_fstypename,
           fs.f_mntonname, fs.f_mntfromname);

    if (close(fd) != 0) {
        int error = errno;
        fprintf(stderr, "volume_identity path=%s close_error=%d\n", path, error);
        return -1;
    }
    return 0;
}

int main(void) {
    const char *paths[] = {
        "/",
        "/System",
        "/System/Volumes/Data",
        "/Users",
        "/Applications",
        "/Library",
        "/System/Volumes/Preboot"
    };
    const size_t required = sizeof(paths) / sizeof(paths[0]);
    size_t observed = 0;
    size_t failures = 0;

    puts("macOS APFS volume identity probe");
    for (size_t i = 0; i < required; ++i) {
        if (inspect(paths[i]) == 0) {
            ++observed;
        } else {
            ++failures;
        }
    }

    printf("volume_identity_summary observed=%zu required=%zu failures=%zu\n",
           observed, required, failures);
    return failures == 0 && observed == required ? EXIT_SUCCESS : EXIT_FAILURE;
}
