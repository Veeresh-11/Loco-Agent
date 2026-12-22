#include <sys/attr.h>
#include <sys/mount.h>
#include <sys/stat.h>
#include <fcntl.h>
#include <stdint.h>
#include <limits.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
#include <errno.h>

static int valid_record_frame(size_t cursor, uint32_t record_len, int has_next) {
    if ((cursor & 7u) != 0 || record_len > SIZE_MAX - cursor) {
        return 0;
    }
    if (has_next && (record_len & 7u) != 0) {
        return 0;
    }
    return 1;
}

static int record_frame_self_test(void) {
    return valid_record_frame(0, 48, 1) &&
           !valid_record_frame(4, 48, 0) &&
           !valid_record_frame(0, 49, 1) &&
           valid_record_frame(0, 49, 0) &&
           !valid_record_frame(SIZE_MAX - 3, 8, 0);
}

static int has_required_record_attributes(attribute_set_t returned) {
    const uint32_t required = ATTR_CMN_NAME | ATTR_CMN_FSID | ATTR_CMN_FLAGS;
    return (returned.commonattr & required) == required;
}

static int required_attributes_self_test(void) {
    attribute_set_t returned;
    memset(&returned, 0, sizeof(returned));
    returned.commonattr = ATTR_CMN_NAME | ATTR_CMN_FSID | ATTR_CMN_FLAGS;
    if (!has_required_record_attributes(returned)) return 0;
    returned.commonattr &= ~ATTR_CMN_NAME;
    if (has_required_record_attributes(returned)) return 0;
    returned.commonattr = ATTR_CMN_NAME | ATTR_CMN_FLAGS;
    if (has_required_record_attributes(returned)) return 0;
    returned.commonattr = ATTR_CMN_NAME | ATTR_CMN_FSID;
    if (has_required_record_attributes(returned)) return 0;
    return 1;
}

static int validate_name_payload(const unsigned char *record, size_t record_len,
                                 size_t ref_offset, size_t fixed_fields_end,
                                 char *name, size_t name_capacity) {
    if (ref_offset > record_len || sizeof(attrreference_t) > record_len - ref_offset ||
        fixed_fields_end > record_len || name == NULL || name_capacity == 0) return 0;
    attrreference_t ref;
    memcpy(&ref, record + ref_offset, sizeof(ref));
    if (ref.attr_dataoffset < 0 || ref.attr_length == 0 || ref.attr_length > name_capacity) return 0;
    size_t delta = (size_t)ref.attr_dataoffset;
    if (delta > SIZE_MAX - ref_offset) return 0;
    size_t start = ref_offset + delta;
    if (start < fixed_fields_end || start > record_len ||
        (size_t)ref.attr_length > record_len - start) return 0;
    const unsigned char *bytes = record + start;
    if (bytes[ref.attr_length - 1] != '\0') return 0;
    memcpy(name, bytes, ref.attr_length);
    return 1;
}

static int name_payload_self_test(void) {
    unsigned char record[128];
    memset(record, 0, sizeof(record));
    const size_t ref_offset = 16;
    const size_t fixed_end = ref_offset + sizeof(attrreference_t) + sizeof(fsid_t) + sizeof(uint32_t);
    attrreference_t ref;
    char name[32];
    memcpy(record + fixed_end, "Users", 6);
    ref.attr_dataoffset = (int32_t)(fixed_end - ref_offset);
    ref.attr_length = 6;
    memcpy(record + ref_offset, &ref, sizeof(ref));
    if (!validate_name_payload(record, sizeof(record), ref_offset, fixed_end, name, sizeof(name)) ||
        strcmp(name, "Users") != 0) return 0;
    ref.attr_dataoffset = (int32_t)sizeof(ref);
    memcpy(record + ref_offset, &ref, sizeof(ref));
    if (validate_name_payload(record, sizeof(record), ref_offset, fixed_end, name, sizeof(name))) return 0;
    ref.attr_dataoffset = -1;
    memcpy(record + ref_offset, &ref, sizeof(ref));
    if (validate_name_payload(record, sizeof(record), ref_offset, fixed_end, name, sizeof(name))) return 0;
    ref.attr_dataoffset = INT32_MAX;
    memcpy(record + ref_offset, &ref, sizeof(ref));
    if (validate_name_payload(record, sizeof(record), ref_offset, fixed_end, name, sizeof(name))) return 0;
    ref.attr_dataoffset = (int32_t)(fixed_end - ref_offset);
    ref.attr_length = 8;
    memcpy(record + ref_offset, &ref, sizeof(ref));
    if (validate_name_payload(record, sizeof(record), ref_offset, fixed_end, name, sizeof(name))) return 0;
    ref.attr_length = 5;
    memcpy(record + fixed_end + 4, "X", 1);
    memcpy(record + ref_offset, &ref, sizeof(ref));
    if (validate_name_payload(record, sizeof(record), ref_offset, fixed_end, name, sizeof(name))) return 0;
    return 1;
}

static void dump_record(const unsigned char *record, size_t record_len) {
    uint32_t declared_len = 0;
    attribute_set_t returned;
    memcpy(&declared_len, record, sizeof(declared_len));
    if (declared_len != record_len || record_len < sizeof(uint32_t) + sizeof(attribute_set_t)) {
        fprintf(stderr, "invalid record length: declared=%u available=%zu\n", declared_len, record_len);
        exit(2);
    }

    memcpy(&returned, record + sizeof(uint32_t), sizeof(returned));
    if (!has_required_record_attributes(returned)) {
        fprintf(stderr, "required common attributes were not returned\\n");
        exit(2);
    }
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
    if (returned.commonattr & ATTR_CMN_NAME) {
        size_t ref_offset = offset;
        size_t fixed_end = offset;
        if (sizeof(attrreference_t) > record_len - fixed_end) {
            fprintf(stderr, "truncated ATTR_CMN_NAME reference\\n");
            exit(2);
        }
        fixed_end += sizeof(attrreference_t);
        if ((returned.commonattr & ATTR_CMN_FSID) != 0) {
            if (sizeof(fsid_t) > record_len - fixed_end) { fprintf(stderr, "truncated ATTR_CMN_FSID\\n"); exit(2); }
            fixed_end += sizeof(fsid_t);
        }
        if ((returned.commonattr & ATTR_CMN_FLAGS) != 0) {
            if (sizeof(uint32_t) > record_len - fixed_end) { fprintf(stderr, "truncated ATTR_CMN_FLAGS\\n"); exit(2); }
            fixed_end += sizeof(uint32_t);
        }
        if (!validate_name_payload(record, record_len, ref_offset, fixed_end, name, sizeof(name))) {
            fprintf(stderr, "invalid or overlapping name reference\\n");
            exit(2);
        }
        offset += sizeof(attrreference_t);
    }

    fsid_t entry_fsid = {{0, 0}};
    int has_fsid = (returned.commonattr & ATTR_CMN_FSID) != 0;
    if (has_fsid) {
        if (offset + sizeof(entry_fsid) > record_len) {
            fprintf(stderr, "truncated ATTR_CMN_FSID\n");
            exit(2);
        }
        memcpy(&entry_fsid, record + offset, sizeof(entry_fsid));
        offset += sizeof(entry_fsid);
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
    }

    if (strcmp(name, "Users") == 0 || strcmp(name, "Applications") == 0 ||
        strcmp(name, "Library") == 0 || strcmp(name, "System") == 0) {
        printf("entry=%s record_len=%u returned_common=0x%08x error=%u ",
               name, declared_len, returned.commonattr, entry_error);
        if (has_fsid) {
            printf("fsid=(%d,%d) ", entry_fsid.val[0], entry_fsid.val[1]);
        } else {
            printf("fsid=NOT_RETURNED ");
        }
        if (has_flags) {
            printf("flags=0x%08x flags_offset=%zu ", flags, flags_offset);
        } else {
            printf("flags=NOT_RETURNED ");
        }
        printf("raw=");
        size_t dump_len = record_len < 64 ? record_len : 64;
        for (size_t i = 0; i < dump_len; ++i) {
            printf("%02x", record[i]);
        }
        printf("\n");
    }
}


static void print_identity_result(const char *api, const char *path,
                                    const unsigned char *buffer, size_t capacity) {
    uint32_t length = 0;
    attribute_set_t returned;
    if (capacity < sizeof(length) + sizeof(returned)) {
        printf("%s path=%s malformed_capacity=%zu\n", api, path, capacity);
        return;
    }
    memcpy(&length, buffer, sizeof(length));
    if (length < sizeof(length) + sizeof(returned) || length > capacity) {
        printf("%s path=%s malformed_length=%u\n", api, path, length);
        return;
    }
    memcpy(&returned, buffer + sizeof(length), sizeof(returned));
    size_t offset = sizeof(length) + sizeof(returned);
    fsid_t fsid = {{0, 0}};
    uint32_t flags = 0;
    int has_fsid = (returned.commonattr & ATTR_CMN_FSID) != 0;
    int has_flags = (returned.commonattr & ATTR_CMN_FLAGS) != 0;
    if (has_fsid) {
        if (offset + sizeof(fsid) > length) {
            printf("%s path=%s fsid=TRUNCATED returned=0x%08x\n",
                   api, path, returned.commonattr);
            return;
        }
        memcpy(&fsid, buffer + offset, sizeof(fsid));
        offset += sizeof(fsid);
    }
    if (has_flags) {
        if (offset + sizeof(flags) > length) {
            printf("%s path=%s flags=TRUNCATED returned=0x%08x\n",
                   api, path, returned.commonattr);
            return;
        }
        memcpy(&flags, buffer + offset, sizeof(flags));
    }
    printf("%s path=%s fsid=", api, path);
    if (has_fsid) {
        printf("(%d,%d)", fsid.val[0], fsid.val[1]);
    } else {
        printf("NOT_RETURNED");
    }
    printf(" flags=");
    if (has_flags) {
        printf("0x%08x", flags);
    } else {
        printf("NOT_RETURNED");
    }
    printf(" returned=0x%08x\n", returned.commonattr);
}

static void print_path_api_flags(int rootfd, const char *path) {
    struct attrlist attrs;
    memset(&attrs, 0, sizeof(attrs));
    attrs.bitmapcount = ATTR_BIT_MAP_COUNT;
    attrs.commonattr = ATTR_CMN_RETURNED_ATTRS | ATTR_CMN_FSID | ATTR_CMN_FLAGS;

    unsigned char buffer[256] __attribute__((aligned(8)));
    int result = getattrlistat(rootfd, path, &attrs, buffer, sizeof(buffer),
                               FSOPT_NOFOLLOW_ANY | FSOPT_RESOLVE_BENEATH);
    if (result != 0) {
        printf("getattrlistat path=%s options=NOFOLLOW_ANY|RESOLVE_BENEATH error=%d\n",
               path, errno);
    } else {
        print_identity_result("getattrlistat", path, buffer, sizeof(buffer));
    }

    int childfd = openat(rootfd, path, O_RDONLY | O_DIRECTORY | O_CLOEXEC | O_NOFOLLOW);
    if (childfd < 0) {
        printf("openat path=%s O_NOFOLLOW error=%d\n", path, errno);
        return;
    }
    memset(&attrs, 0, sizeof(attrs));
    attrs.bitmapcount = ATTR_BIT_MAP_COUNT;
    attrs.commonattr = ATTR_CMN_RETURNED_ATTRS | ATTR_CMN_FSID | ATTR_CMN_FLAGS;
    memset(buffer, 0, sizeof(buffer));
    result = fgetattrlist(childfd, &attrs, buffer, sizeof(buffer), 0);
    if (result != 0) {
        printf("fgetattrlist path=%s error=%d\n", path, errno);
    } else {
        print_identity_result("fgetattrlist", path, buffer, sizeof(buffer));
    }
    close(childfd);
}


int main(void) {
    if (!record_frame_self_test() || !name_payload_self_test() || !required_attributes_self_test()) {
        fprintf(stderr, "record-frame validation self-test failed\n");
        return 3;
    }

    struct attrlist attrs;
    memset(&attrs, 0, sizeof(attrs));
    attrs.bitmapcount = ATTR_BIT_MAP_COUNT;
    attrs.commonattr = ATTR_CMN_RETURNED_ATTRS | ATTR_CMN_NAME | ATTR_CMN_FSID |
                       ATTR_CMN_FLAGS | ATTR_CMN_ERROR;

    int dirfd = open("/", O_RDONLY | O_CLOEXEC);
    if (dirfd < 0) {
        perror("open(/)");
        return 1;
    }

    struct statfs parent_stat;
    if (fstatfs(dirfd, &parent_stat) != 0) {
        perror("fstatfs(/)");
        close(dirfd);
        return 1;
    }
    printf("parent=/ fsid=(%d,%d)\n", parent_stat.f_fsid.val[0], parent_stat.f_fsid.val[1]);

    unsigned char buffer[64 * 1024] __attribute__((aligned(8)));
    for (;;) {
        int count = getattrlistbulk(dirfd, &attrs, buffer, sizeof(buffer), 0);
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
            if ((cursor & 7u) != 0 || cursor > sizeof(buffer) - sizeof(uint32_t)) {
                fprintf(stderr, "record header is outside buffer or not 8-byte aligned\n");
                close(dirfd);
                return 2;
            }
            uint32_t record_len = 0;
            memcpy(&record_len, buffer + cursor, sizeof(record_len));
            if (record_len < sizeof(uint32_t) + sizeof(attribute_set_t) ||
                record_len > sizeof(buffer) - cursor ||
                !valid_record_frame(cursor, record_len, i + 1 < count)) {
                fprintf(stderr, "invalid bulk record framing: length=%u cursor=%zu remaining=%zu next=%d\n",
                        record_len, cursor, sizeof(buffer) - cursor, i + 1 < count);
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

    close(dirfd);
    return 0;
}
