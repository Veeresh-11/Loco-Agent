#include <sys/attr.h>
#include <sys/stat.h>
#include <fcntl.h>
#include <stdint.h>
#include <limits.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
#include <errno.h>

static int add_size(size_t left, size_t right, size_t *result) {
    if (right > SIZE_MAX - left) return 0;
    *result = left + right;
    return 1;
}

/* XNU rounds bulk records to 8 bytes only when the rounded length fits in
 * the remaining output buffer. A short final record may therefore be
 * unpadded only when its rounded length cannot fit.
 */
static int bulk_record_boundary_valid(size_t cursor, size_t record_len,
                                      size_t remaining_capacity, int is_last) {
    if (cursor % 8u != 0 || record_len > remaining_capacity) return 0;
    if (record_len % 8u == 0) return 1;
    if (!is_last || record_len > SIZE_MAX - 7u) return 0;
    size_t rounded = (record_len + 7u) & ~(size_t)7u;
    return rounded > remaining_capacity;
}

static int get_reference_range(const unsigned char *record, size_t record_len,
                               size_t reference_offset, size_t minimum_payload_offset,
                               size_t minimum_length, size_t maximum_length,
                               size_t *payload_start, size_t *payload_end) {
    attrreference_t reference;
    size_t reference_end, end;
    int64_t signed_start;

    if (!add_size(reference_offset, sizeof(reference), &reference_end) ||
        reference_end > record_len ||
        reference_offset % sizeof(uint32_t) != 0) {
        return 0;
    }

    memcpy(&reference, record + reference_offset, sizeof(reference));
    signed_start = (int64_t)reference_offset + (int64_t)reference.attr_dataoffset;
    if (signed_start < 0 || (uint64_t)signed_start > SIZE_MAX) return 0;
    *payload_start = (size_t)signed_start;

    if (*payload_start % sizeof(uint32_t) != 0 ||
        *payload_start < reference_end ||
        *payload_start < minimum_payload_offset ||
        reference.attr_length < minimum_length ||
        reference.attr_length > maximum_length ||
        !add_size(*payload_start, (size_t)reference.attr_length, &end) ||
        end > record_len) {
        return 0;
    }

    *payload_end = end;
    return 1;
}

static void dump_record(const unsigned char *record, size_t record_len) {
    uint32_t declared_len = 0, entry_error = 0, flags = 0;
    attribute_set_t returned;
    const size_t header_size = sizeof(uint32_t) + sizeof(attribute_set_t);
    size_t offset, name_start = 0, name_end = 0, path_start = 0, path_end = 0;
    size_t flags_offset = 0;
    char name[NAME_MAX * 3 + 1] = {0};
    char nofirmlink_path[PATH_MAX + 1] = {0};

    if (record == NULL || record_len < header_size || record_len > 64u * 1024u) {
        fprintf(stderr, "invalid record buffer length: %zu\n", record_len);
        exit(2);
    }

    memcpy(&declared_len, record, sizeof(declared_len));
    if ((size_t)declared_len != record_len) {
        fprintf(stderr, "record length mismatch: declared=%u available=%zu\n",
                declared_len, record_len);
        exit(2);
    }

    memcpy(&returned, record + sizeof(uint32_t), sizeof(returned));

    /* This probe requests all three attributes; missing fields invalidate the sample. */
    if ((returned.commonattr & ATTR_CMN_NAME) == 0 ||
        (returned.commonattr & ATTR_CMN_FLAGS) == 0 ||
        (returned.forkattr & ATTR_CMNEXT_NOFIRMLINKPATH) == 0) {
        fprintf(stderr, "required attributes missing: common=0x%08x fork=0x%08x\n",
                returned.commonattr, returned.forkattr);
        exit(2);
    }

    offset = header_size;
    if (returned.commonattr & ATTR_CMN_ERROR) {
        size_t error_end;
        if (!add_size(offset, sizeof(entry_error), &error_end) || error_end > record_len) {
            fprintf(stderr, "truncated ATTR_CMN_ERROR\n");
            exit(2);
        }
        memcpy(&entry_error, record + offset, sizeof(entry_error));
        if (entry_error != 0) {
            fprintf(stderr, "per-entry getattrlistbulk error=%u\n", entry_error);
            exit(2);
        }
        offset = error_end;
    }

    {
        size_t name_reference_end, minimum_name_payload;
        if (!add_size(offset, sizeof(attrreference_t), &name_reference_end) ||
            !add_size(name_reference_end, sizeof(uint32_t) + sizeof(attrreference_t),
                      &minimum_name_payload) ||
            !get_reference_range(record, record_len, offset, minimum_name_payload,
                                 2, sizeof(name), &name_start, &name_end)) {
            fprintf(stderr, "invalid ATTR_CMN_NAME reference\n");
            exit(2);
        }
        if (record[name_end - 1] != '\0' ||
            memchr(record + name_start, '\0', name_end - name_start - 1) != NULL) {
            fprintf(stderr, "name is not exactly NUL terminated\n");
            exit(2);
        }
        memcpy(name, record + name_start, name_end - name_start);
        offset = name_reference_end;
    }

    flags_offset = offset;
    {
        size_t flags_end;
        if (!add_size(offset, sizeof(flags), &flags_end) || flags_end > record_len) {
            fprintf(stderr, "truncated ATTR_CMN_FLAGS\n");
            exit(2);
        }
        memcpy(&flags, record + offset, sizeof(flags));
        offset = flags_end;
    }

    {
        size_t path_reference_end;
        if (!add_size(offset, sizeof(attrreference_t), &path_reference_end) ||
            !get_reference_range(record, record_len, offset, path_reference_end,
                                 2, sizeof(nofirmlink_path), &path_start, &path_end)) {
            fprintf(stderr, "invalid ATTR_CMNEXT_NOFIRMLINKPATH reference\n");
            exit(2);
        }
        if (record[path_start] != '/' || record[path_end - 1] != '\0' ||
            memchr(record + path_start, '\0', path_end - path_start - 1) != NULL) {
            fprintf(stderr, "no-firmlink path must be absolute and exactly NUL terminated\n");
            exit(2);
        }
        if (name_start < path_end && path_start < name_end) {
            fprintf(stderr, "name and no-firmlink path payloads overlap\n");
            exit(2);
        }
        memcpy(nofirmlink_path, record + path_start, path_end - path_start);
        offset = path_reference_end;
    }

    if (offset > record_len || name[0] == '\0' || nofirmlink_path[0] != '/') {
        fprintf(stderr, "record fixed fields exceed record boundary\n");
        exit(2);
    }

    if (strcmp(name, "Users") == 0 || strcmp(name, "Applications") == 0 ||
        strcmp(name, "Library") == 0 || strcmp(name, "private") == 0 ||
        strcmp(name, "System") == 0 || strcmp(name, "usr") == 0) {
        printf("entry=%s record_len=%u returned_common=0x%08x error=%u ",
               name, declared_len, returned.commonattr, entry_error);
        printf("flags=0x%08x flags_offset=%zu nofirmlink_path=%s raw=",
               flags, flags_offset, nofirmlink_path);
        {
            size_t dump_len = record_len < 64 ? record_len : 64;
            for (size_t i = 0; i < dump_len; ++i) printf("%02x", record[i]);
        }
        printf("\n");
    }
}

static void dump_bulk_records(const unsigned char *buffer, size_t buffer_len,
                               int count) {
    size_t cursor = 0;

    if (buffer == NULL || count < 0) {
        fprintf(stderr, "invalid bulk record buffer or count\n");
        exit(2);
    }

    for (int i = 0; i < count; ++i) {
        size_t header_end;
        if (!add_size(cursor, sizeof(uint32_t), &header_end) ||
            header_end > buffer_len) {
            fprintf(stderr, "record header outside buffer\n");
            exit(2);
        }

        uint32_t record_len = 0;
        memcpy(&record_len, buffer + cursor, sizeof(record_len));
        size_t remaining = buffer_len - cursor;
        if (record_len < sizeof(uint32_t) + sizeof(attribute_set_t) ||
            (size_t)record_len > remaining) {
            fprintf(stderr, "invalid bulk record length=%u remaining=%zu\n",
                    record_len, remaining);
            exit(2);
        }

        if (!bulk_record_boundary_valid(cursor, (size_t)record_len,
                                        buffer_len - cursor, i + 1 == count)) {
            fprintf(stderr, "invalid bulk record framing: cursor=%zu length=%u last=%d\n",
                    cursor, record_len, i + 1 == count);
            exit(2);
        }

        size_t next_cursor;
        if (!add_size(cursor, (size_t)record_len, &next_cursor) ||
            next_cursor <= cursor || next_cursor > buffer_len) {
            fprintf(stderr, "bulk record cursor overflow\n");
            exit(2);
        }

        dump_record(buffer + cursor, (size_t)record_len);
        cursor = next_cursor;
    }
}

/* 1: flags safely available; 0: requested attribute omitted; -1: malformed.
 * The returned bitmap, not the requested bitmap, governs field decoding.
 */
static int read_returned_flags(const unsigned char *buffer, size_t capacity,
                               attribute_set_t *returned, uint32_t *flags) {
    uint32_t length = 0;
    const size_t header_size = sizeof(length) + sizeof(*returned);
    if (buffer == NULL || returned == NULL || flags == NULL || capacity < header_size) return -1;
    memcpy(&length, buffer, sizeof(length));
    if ((size_t)length < header_size || (size_t)length > capacity) return -1;
    memcpy(returned, buffer + sizeof(length), sizeof(*returned));
    if ((returned->commonattr & ATTR_CMN_FLAGS) == 0) return 0;
    if ((size_t)length < header_size + sizeof(*flags)) return -1;
    memcpy(flags, buffer + header_size, sizeof(*flags));
    return 1;
}

static int should_probe_descriptor_after_path_result(int syscall_result, int flags_status) {
    /* A syscall error or omitted attribute is evidence, not a reason to skip the descriptor API.
       A malformed successful result remains a hard stop for this diagnostic sample. */
    return syscall_result != 0 || flags_status >= 0;
}

static void print_path_api_flags(int rootfd, const char *path) {
    struct attrlist attrs;
    memset(&attrs, 0, sizeof(attrs));
    attrs.bitmapcount = ATTR_BIT_MAP_COUNT;
    attrs.commonattr = ATTR_CMN_RETURNED_ATTRS | ATTR_CMN_FLAGS;

    unsigned char buffer[256] __attribute__((aligned(8)));
    int result = getattrlistat(rootfd, path, &attrs, buffer, sizeof(buffer),
                               FSOPT_NOFOLLOW_ANY | FSOPT_RESOLVE_BENEATH);
    uint32_t length = 0, flags = 0;
    attribute_set_t returned = {0};
    int flags_status = -1;
    if (result != 0) {
        int path_error = errno;
        printf("getattrlistat path=%s options=NOFOLLOW_ANY|RESOLVE_BENEATH error=%d\n",
               path, path_error);
    } else {
        flags_status = read_returned_flags(buffer, sizeof(buffer), &returned, &flags);
        if (flags_status < 0) {
            memcpy(&length, buffer, sizeof(length));
            printf("getattrlistat path=%s malformed_length=%u\n", path, length);
        } else if (flags_status == 0) {
            printf("getattrlistat path=%s flags=NOT_RETURNED returned=0x%08x\n", path, returned.commonattr);
        } else {
            printf("getattrlistat path=%s options=NOFOLLOW_ANY|RESOLVE_BENEATH flags=0x%08x returned=0x%08x\n",
                   path, flags, returned.commonattr);
        }
    }
    if (!should_probe_descriptor_after_path_result(result, flags_status)) {
        return;
    }

    int childfd = openat(rootfd, path, O_RDONLY | O_DIRECTORY | O_CLOEXEC | O_NOFOLLOW);
    if (childfd < 0) {
        printf("openat path=%s O_NOFOLLOW error=%d\n", path, errno);
        return;
    }
    memset(&attrs, 0, sizeof(attrs));
    attrs.bitmapcount = ATTR_BIT_MAP_COUNT;
    attrs.commonattr = ATTR_CMN_RETURNED_ATTRS | ATTR_CMN_FLAGS;
    memset(buffer, 0, sizeof(buffer));
    result = fgetattrlist(childfd, &attrs, buffer, sizeof(buffer), 0);
    if (result != 0) {
        printf("fgetattrlist path=%s error=%d\n", path, errno);
    } else {
        int flags_status = read_returned_flags(buffer, sizeof(buffer), &returned, &flags);
        if (flags_status > 0) {
            printf("fgetattrlist path=%s flags=0x%08x returned=0x%08x\n", path, flags, returned.commonattr);
        } else if (flags_status == 0) {
            printf("fgetattrlist path=%s flags=NOT_RETURNED returned=0x%08x\n", path, returned.commonattr);
        } else {
            memcpy(&length, buffer, sizeof(length));
            printf("fgetattrlist path=%s malformed_length=%u\n", path, length);
        }
    }
    close(childfd);
}

int main(void) {
    struct attrlist attrs;
    memset(&attrs, 0, sizeof(attrs));
    attrs.bitmapcount = ATTR_BIT_MAP_COUNT;
    attrs.commonattr = ATTR_CMN_RETURNED_ATTRS | ATTR_CMN_NAME |
                       ATTR_CMN_FLAGS | ATTR_CMN_ERROR;
    attrs.forkattr = ATTR_CMNEXT_NOFIRMLINKPATH;

    int dirfd = open("/", O_RDONLY | O_CLOEXEC);
    if (dirfd < 0) {
        perror("open(/)");
        return 1;
    }

    unsigned char buffer[64 * 1024] __attribute__((aligned(8)));
    for (;;) {
        int count = getattrlistbulk(dirfd, &attrs, buffer, sizeof(buffer), FSOPT_ATTR_CMN_EXTENDED);
        if (count < 0) {
            perror("getattrlistbulk(/)");
            close(dirfd);
            return 1;
        }
        if (count == 0) {
            break;
        }

        dump_bulk_records(buffer, sizeof(buffer), count);
    }

    print_path_api_flags(dirfd, "Users");
    print_path_api_flags(dirfd, "Applications");
    print_path_api_flags(dirfd, "Library");
    print_path_api_flags(dirfd, "private");

    close(dirfd);
    return 0;
}
