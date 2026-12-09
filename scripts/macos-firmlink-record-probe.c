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

static void dump_record(const unsigned char *record, size_t record_len) {
    uint32_t declared_len = 0;
    attribute_set_t returned;
    memcpy(&declared_len, record, sizeof(declared_len));
    if (declared_len != record_len || record_len < sizeof(uint32_t) + sizeof(attribute_set_t)) {
        fprintf(stderr, "invalid record length: declared=%u available=%zu\n", declared_len, record_len);
        exit(2);
    }

    memcpy(&returned, record + sizeof(uint32_t), sizeof(returned));
    size_t offset = sizeof(uint32_t) + sizeof(returned);
    uint32_t entry_error = 0;
    if (returned.commonattr & ATTR_CMN_ERROR) {
        if (offset + sizeof(entry_error) > record_len) {
            fprintf(stderr, "truncated ATTR_CMN_ERROR\n");
            exit(2);
        }
        memcpy(&entry_error, record + offset, sizeof(entry_error));
        offset += sizeof(entry_error);
    }

    char name[NAME_MAX * 3 + 1];
    name[0] = '\0';
    int64_t name_start = 0;
    uint32_t name_length = 0;
    if (returned.commonattr & ATTR_CMN_NAME) {
        attrreference_t name_ref;
        if (offset + sizeof(name_ref) > record_len) {
            fprintf(stderr, "truncated ATTR_CMN_NAME reference\n");
            exit(2);
        }
        memcpy(&name_ref, record + offset, sizeof(name_ref));
        size_t name_ref_end = offset + sizeof(name_ref);
        name_start = (int64_t)offset + (int64_t)name_ref.attr_dataoffset;
        name_length = name_ref.attr_length;
        size_t trailing_fixed_fields = 0;
        if (returned.commonattr & ATTR_CMN_FLAGS) {
            trailing_fixed_fields += sizeof(uint32_t);
        }
        if (returned.forkattr & ATTR_CMNEXT_NOFIRMLINKPATH) {
            trailing_fixed_fields += sizeof(attrreference_t);
        }
        size_t minimum_name_start = name_ref_end + trailing_fixed_fields;
        if (name_start < 0 || (uint64_t)name_start < minimum_name_start ||
            name_ref.attr_length < 2 ||
            (uint64_t)name_start + name_ref.attr_length > record_len ||
            name_ref.attr_length > sizeof(name)) {
            fprintf(stderr, "invalid name reference: offset=%lld length=%u record=%zu\n",
                    (long long)name_start, name_ref.attr_length, record_len);
            exit(2);
        }
        const unsigned char *name_bytes = record + (size_t)name_start;
        if (name_bytes[name_ref.attr_length - 1] != '\0' ||
            memchr(name_bytes, '\0', name_ref.attr_length - 1) != NULL) {
            fprintf(stderr, "name is not exactly NUL terminated\n");
            exit(2);
        }
        memcpy(name, name_bytes, name_ref.attr_length);
        offset += sizeof(name_ref);
    }

    uint32_t flags = 0;
    int has_flags = (returned.commonattr & ATTR_CMN_FLAGS) != 0;
    size_t flags_offset = offset;
    if (has_flags) {
        if (offset + sizeof(flags) > record_len) {
            fprintf(stderr, "truncated ATTR_CMN_FLAGS\n");
            exit(2);
        }
        memcpy(&flags, record + offset, sizeof(flags));
        offset += sizeof(flags);
    }

    char nofirmlink_path[PATH_MAX + 1];
    nofirmlink_path[0] = '\0';
    int has_nofirmlink_path =
        (returned.forkattr & ATTR_CMNEXT_NOFIRMLINKPATH) != 0;
    if (has_nofirmlink_path) {
        attrreference_t path_ref;
        if (offset + sizeof(path_ref) > record_len) {
            fprintf(stderr, "truncated ATTR_CMNEXT_NOFIRMLINKPATH reference\n");
            exit(2);
        }
        memcpy(&path_ref, record + offset, sizeof(path_ref));
        size_t path_ref_end = offset + sizeof(path_ref);
        int64_t path_start = (int64_t)offset + (int64_t)path_ref.attr_dataoffset;
        if (path_start < 0 || (uint64_t)path_start < path_ref_end ||
            path_ref.attr_length < 2 ||
            path_ref.attr_length > sizeof(nofirmlink_path) ||
            (uint64_t)path_start + path_ref.attr_length > record_len) {
            fprintf(stderr, "invalid nofirmlink path reference: offset=%lld length=%u record=%zu\n",
                    (long long)path_start, path_ref.attr_length, record_len);
            exit(2);
        }
        const unsigned char *path_bytes = record + (size_t)path_start;
        if (path_bytes[0] != '/' || path_bytes[path_ref.attr_length - 1] != '\0' ||
            memchr(path_bytes, '\0', path_ref.attr_length - 1) != NULL) {
            fprintf(stderr, "nofirmlink path is not exactly NUL terminated\n");
            exit(2);
        }
        if ((returned.commonattr & ATTR_CMN_NAME) &&
            (uint64_t)name_start + name_length > (uint64_t)path_start) {
            fprintf(stderr, "name payload overlaps nofirmlink path payload\\n");
            exit(2);
        }
        memcpy(nofirmlink_path, path_bytes, path_ref.attr_length);
    }

    if (strcmp(name, "Users") == 0 || strcmp(name, "Applications") == 0 ||
        strcmp(name, "Library") == 0 || strcmp(name, "private") == 0 ||
        strcmp(name, "System") == 0 || strcmp(name, "usr") == 0) {
        printf("entry=%s record_len=%u returned_common=0x%08x error=%u ",
               name, declared_len, returned.commonattr, entry_error);
        if (has_flags) {
            printf("flags=0x%08x flags_offset=%zu ", flags, flags_offset);
        } else {
            printf("flags=NOT_RETURNED ");
        }
        if (has_nofirmlink_path) {
            printf("nofirmlink_path=%s ", nofirmlink_path);
        } else {
            printf("nofirmlink_path=NOT_RETURNED ");
        }
        printf("raw=");
        size_t dump_len = record_len < 64 ? record_len : 64;
        for (size_t i = 0; i < dump_len; ++i) {
            printf("%02x", record[i]);
        }
        printf("\n");
    }
}


/* 1: flags safely available; 0: requested attribute omitted; -1: malformed.
 * The returned bitmap, not the requested bitmap, governs field decoding.
 */
static int read_returned_flags(const unsigned char *buffer, size_t capacity,
                               attribute_set_t *returned, uint32_t *flags) {
    uint32_t length = 0;
    const size_t header_size = sizeof(length) + sizeof(*returned);
    if (buffer == NULL || returned == NULL || flags == NULL ||
        capacity < header_size) return -1;
    memcpy(&length, buffer, sizeof(length));
    if ((size_t)length < header_size || (size_t)length > capacity) return -1;
    memcpy(returned, buffer + sizeof(length), sizeof(*returned));
    if ((returned->commonattr & ATTR_CMN_FLAGS) == 0) return 0;
    if ((size_t)length < header_size + sizeof(*flags)) return -1;
    memcpy(flags, buffer + header_size, sizeof(*flags));
    return 1;
}

static int should_probe_descriptor_after_path_result(int syscall_result,
                                                      int flags_status) {
    /* Errors and omitted fields still permit an independent descriptor sample.
       A malformed successful response is a hard stop for this diagnostic path. */
    return syscall_result != 0 || flags_status >= 0;
}

static void print_path_api_flags(int rootfd, const char *path) {
    struct attrlist attrs;
    memset(&attrs, 0, sizeof(attrs));
    attrs.bitmapcount = ATTR_BIT_MAP_COUNT;
    attrs.commonattr = ATTR_CMN_RETURNED_ATTRS | ATTR_CMN_FLAGS;

    unsigned char buffer[256] __attribute__((aligned(8)));
    uint32_t length = 0, flags = 0;
    attribute_set_t returned = {0};
    int result = getattrlistat(rootfd, path, &attrs, buffer, sizeof(buffer),
                               FSOPT_NOFOLLOW_ANY | FSOPT_RESOLVE_BENEATH);
    int flags_status = -1;
    if (result != 0) {
        int path_error = errno;
        printf("getattrlistat path=%s options=NOFOLLOW_ANY|RESOLVE_BENEATH error=%d\\n",
               path, path_error);
    } else {
        flags_status = read_returned_flags(buffer, sizeof(buffer), &returned, &flags);
        if (flags_status < 0) {
            memcpy(&length, buffer, sizeof(length));
            printf("getattrlistat path=%s malformed_length=%u\\n", path, length);
        } else if (flags_status == 0) {
            printf("getattrlistat path=%s flags=NOT_RETURNED returned=0x%08x\\n",
                   path, returned.commonattr);
        } else {
            printf("getattrlistat path=%s options=NOFOLLOW_ANY|RESOLVE_BENEATH flags=0x%08x returned=0x%08x\\n",
                   path, flags, returned.commonattr);
        }
    }
    if (!should_probe_descriptor_after_path_result(result, flags_status)) {
        return;
    }

    int childfd = openat(rootfd, path, O_RDONLY | O_DIRECTORY | O_CLOEXEC | O_NOFOLLOW);
    if (childfd < 0) {
        printf("openat path=%s O_NOFOLLOW error=%d\\n", path, errno);
        return;
    }
    memset(&attrs, 0, sizeof(attrs));
    attrs.bitmapcount = ATTR_BIT_MAP_COUNT;
    attrs.commonattr = ATTR_CMN_RETURNED_ATTRS | ATTR_CMN_FLAGS;
    memset(buffer, 0, sizeof(buffer));
    result = fgetattrlist(childfd, &attrs, buffer, sizeof(buffer), 0);
    if (result != 0) {
        printf("fgetattrlist path=%s error=%d\\n", path, errno);
    } else {
        flags_status = read_returned_flags(buffer, sizeof(buffer), &returned, &flags);
        if (flags_status > 0) {
            printf("fgetattrlist path=%s flags=0x%08x returned=0x%08x\\n",
                   path, flags, returned.commonattr);
        } else if (flags_status == 0) {
            printf("fgetattrlist path=%s flags=NOT_RETURNED returned=0x%08x\\n",
                   path, returned.commonattr);
        } else {
            memcpy(&length, buffer, sizeof(length));
            printf("fgetattrlist path=%s malformed_length=%u\\n", path, length);
        }
    }
    close(childfd);
}

#define MAX_DARWIN_NAME_BYTES (NAME_MAX * 3 + 1)

/* Validate Darwin attrreference layout before using a payload pointer.
 * XNU requires both the reference field and its payload to be 4-byte aligned.
 */
static int attr_reference_range_is_valid(size_t record_len, size_t reference_offset,
                                         attrreference_t reference,
                                         size_t minimum_payload_len,
                                         size_t maximum_payload_len,
                                         size_t *payload_start_out,
                                         size_t *payload_end_out) {
    if (payload_start_out == NULL || payload_end_out == NULL ||
        reference_offset % sizeof(uint32_t) != 0 ||
        reference_offset > record_len ||
        sizeof(reference) > record_len - reference_offset) return 0;

    int64_t start_signed = (int64_t)reference_offset +
                           (int64_t)reference.attr_dataoffset;
    if (start_signed < 0) return 0;
    size_t start = (size_t)start_signed;
    size_t length = (size_t)reference.attr_length;
    size_t reference_end = reference_offset + sizeof(reference);
    if (start % sizeof(uint32_t) != 0 || start < reference_end ||
        length < minimum_payload_len || length > maximum_payload_len ||
        start > record_len || length > record_len - start) return 0;

    *payload_start_out = start;
    *payload_end_out = start + length;
    return 1;
}

static int probe_nested_firmlink(const char *parent_path, const char *entry_name, const char *expected_path) {
    int dirfd = open(parent_path, O_RDONLY | O_DIRECTORY | O_CLOEXEC);
    if (dirfd < 0) {
        printf("nested_firmlink parent=%s name=%s open_error=%d\n", parent_path, entry_name, errno);
        return 1;
    }

    struct attrlist attrs;
    memset(&attrs, 0, sizeof(attrs));
    attrs.bitmapcount = ATTR_BIT_MAP_COUNT;
    attrs.commonattr = ATTR_CMN_RETURNED_ATTRS | ATTR_CMN_NAME |
                       ATTR_CMN_FLAGS | ATTR_CMN_ERROR;
    attrs.forkattr = ATTR_CMNEXT_NOFIRMLINKPATH;

    unsigned char buffer[64 * 1024] __attribute__((aligned(8)));
    for (;;) {
        int count = getattrlistbulk(dirfd, &attrs, buffer, sizeof(buffer),
                                    FSOPT_ATTR_CMN_EXTENDED);
        if (count < 0) {
            printf("nested_firmlink parent=%s name=%s bulk_error=%d\n", parent_path, entry_name, errno);
            close(dirfd);
            return 1;
        }
        if (count == 0) break;

        size_t cursor = 0;
        for (int i = 0; i < count; ++i) {
            if (cursor + sizeof(uint32_t) + sizeof(attribute_set_t) > sizeof(buffer)) {
                printf("nested_firmlink parent=%s name=%s truncated_header\n", parent_path, entry_name);
                close(dirfd);
                return 1;
            }
            uint32_t record_len = 0;
            attribute_set_t returned;
            memcpy(&record_len, buffer + cursor, sizeof(record_len));
            if (record_len < sizeof(uint32_t) + sizeof(returned) ||
                record_len > sizeof(buffer) - cursor) {
                printf("nested_firmlink parent=%s name=%s invalid_record_length=%u\n",
                       parent_path, entry_name, record_len);
                close(dirfd);
                return 1;
            }

            const unsigned char *record = buffer + cursor;
            memcpy(&returned, record + sizeof(record_len), sizeof(returned));
            size_t offset = sizeof(record_len) + sizeof(returned);
            int32_t entry_error = 0;
            if (returned.commonattr & ATTR_CMN_ERROR) {
                if (offset + sizeof(entry_error) > record_len) {
                    printf("nested_firmlink parent=%s name=%s truncated_entry_error\n", parent_path, entry_name);
                    close(dirfd);
                    return 1;
                }
                memcpy(&entry_error, record + offset, sizeof(entry_error));
                offset += sizeof(entry_error);
            }
            if (entry_error != 0 || !(returned.commonattr & ATTR_CMN_NAME) ||
                !(returned.commonattr & ATTR_CMN_FLAGS) ||
                !(returned.forkattr & ATTR_CMNEXT_NOFIRMLINKPATH)) {
                cursor += record_len;
                continue;
            }

            attrreference_t name_ref;
            if (offset + sizeof(name_ref) > record_len) {
                printf("nested_firmlink parent=%s name=%s truncated_name_ref\n", parent_path, entry_name);
                close(dirfd);
                return 1;
            }
            memcpy(&name_ref, record + offset, sizeof(name_ref));
            size_t name_ref_end = offset + sizeof(name_ref);
            size_t name_start = 0, name_end = 0;
            if (!attr_reference_range_is_valid(record_len, offset, name_ref, 2,
                                                MAX_DARWIN_NAME_BYTES, &name_start, &name_end) ||
                record[name_end - 1] != '\0') {
                printf("nested_firmlink parent=%s name=%s invalid_name_ref\n", parent_path, entry_name);
                close(dirfd);
                return 1;
            }

            char name[MAX_DARWIN_NAME_BYTES];
            memcpy(name, record + name_start, name_ref.attr_length);
            if (strcmp(name, entry_name) != 0) {
                cursor += record_len;
                continue;
            }

            offset = name_ref_end;
            if (offset + sizeof(uint32_t) + sizeof(attrreference_t) > record_len) {
                printf("nested_firmlink parent=%s name=%s truncated_fixed_fields\n", parent_path, entry_name);
                close(dirfd);
                return 1;
            }
            uint32_t flags = 0;
            memcpy(&flags, record + offset, sizeof(flags));
            offset += sizeof(flags);
            attrreference_t path_ref;
            memcpy(&path_ref, record + offset, sizeof(path_ref));
            size_t path_ref_end = offset + sizeof(path_ref);
            size_t path_start = 0, path_end = 0;
            if (!attr_reference_range_is_valid(record_len, offset, path_ref, 2,
                                                PATH_MAX, &path_start, &path_end) ||
                path_start < path_ref_end ||
                name_start < path_ref_end ||
                name_end > path_start ||
                record[path_end - 1] != '\0' ||
                memchr(record + path_start, '\0', path_ref.attr_length) !=
                    record + path_end - 1) {
                printf("nested_firmlink parent=%s name=%s invalid_path_ref_or_overlap\n", parent_path, entry_name);
                close(dirfd);
                return 1;
            }

            const char *resolved_path = (const char *)(record + (size_t)path_start);
            if (strcmp(resolved_path, expected_path) != 0) {
                printf("nested_firmlink parent=%s name=%s flags=0x%08x path=%s expected=%s match=no\n",
                       parent_path, entry_name, flags, resolved_path, expected_path);
                close(dirfd);
                return 1;
            }
            printf("nested_firmlink parent=%s name=%s flags=0x%08x nofirmlink_path=%s expected=%s match=yes\n",
                   parent_path, entry_name, flags, resolved_path, expected_path);
            close(dirfd);
            return 0;
        }
    }

    printf("nested_firmlink parent=%s name=%s not_found_in_bulk_listing\n", parent_path, entry_name);
    close(dirfd);
    return 1;
}

static int probe_nested_system_library_firmlinks(void) {
    FILE *map = fopen("/usr/share/firmlinks", "r");
    if (map == NULL) {
        printf("nested_firmlink map_open_error=%d\n", errno);
        return 1;
    }

    char line[PATH_MAX * 2];
    char source[PATH_MAX];
    char target[PATH_MAX];
    const char prefix[] = "/System/Library/";
    size_t tested = 0;
    while (fgets(line, sizeof(line), map) != NULL) {
        if (sscanf(line, "%1023s %1023s", source, target) != 2) continue;
        if (strncmp(source, prefix, sizeof(prefix) - 1) != 0) continue;
        char *last_slash = strrchr(source, '/');
        if (last_slash == NULL || last_slash == source || last_slash[1] == '\0') continue;
        *last_slash = '\0';
        const char *parent_path = source;
        const char *name = last_slash + 1;

        char expected_path[PATH_MAX];
        int written = snprintf(expected_path, sizeof(expected_path),
                               "/System/Volumes/Data/%s", target);
        if (written < 0 || (size_t)written >= sizeof(expected_path)) {
            printf("nested_firmlink parent=%s name=%s expected_path_too_long\n",
                   parent_path, name);
            fclose(map);
            return 1;
        }
        if (probe_nested_firmlink(parent_path, name, expected_path) != 0) {
            fclose(map);
            return 1;
        }
        tested++;
    }

    fclose(map);
    printf("nested_firmlink entries_tested=%zu\n", tested);
    return tested > 0 ? 0 : 1;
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

        size_t cursor = 0;
        for (int i = 0; i < count; ++i) {
            if (cursor + sizeof(uint32_t) > sizeof(buffer)) {
                fprintf(stderr, "record header outside buffer\n");
                close(dirfd);
                return 2;
            }
            uint32_t record_len = 0;
            memcpy(&record_len, buffer + cursor, sizeof(record_len));
            if (record_len < sizeof(uint32_t) + sizeof(attribute_set_t) ||
                record_len > sizeof(buffer) - cursor) {
                fprintf(stderr, "invalid bulk record length=%u remaining=%zu\n",
                        record_len, sizeof(buffer) - cursor);
                close(dirfd);
                return 2;
            }
            dump_record(buffer + cursor, record_len);
            cursor += record_len;
        }
    }

    print_path_api_flags(dirfd, "Users");
    print_path_api_flags(dirfd, "Applications");
    print_path_api_flags(dirfd, "Library");
    print_path_api_flags(dirfd, "private");

    close(dirfd);
    if (probe_nested_system_library_firmlinks() != 0) {
        return 7;
    }
    return 0;
}
