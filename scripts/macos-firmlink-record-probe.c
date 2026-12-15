#include <sys/attr.h>
#include <sys/stat.h>
#include <sys/param.h>
#include <sys/mount.h>
#include <fcntl.h>
#include <stdint.h>
#include <limits.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
#include <errno.h>
#include <pthread.h>
#include <sched.h>

static int ranges_overlap(size_t left_start, size_t left_length,
                          size_t right_start, size_t right_length) {
    if (left_length == 0 || right_length == 0) return 0;
    if (left_start > SIZE_MAX - left_length ||
        right_start > SIZE_MAX - right_length) return 1;
    return left_start < right_start + right_length &&
           right_start < left_start + left_length;
}

static int attrref_payload_bounds(size_t reference_offset,
                                  const attrreference_t *reference,
                                  size_t record_length,
                                  size_t maximum_payload,
                                  size_t fixed_fields_end,
                                  size_t *payload_offset) {
    if (reference_offset > record_length ||
        sizeof(*reference) > record_length - reference_offset ||
        fixed_fields_end > record_length ||
        reference->attr_dataoffset < (int32_t)sizeof(*reference) ||
        reference->attr_length == 0 ||
        reference->attr_length > maximum_payload) return 0;
    int64_t start = (int64_t)reference_offset + (int64_t)reference->attr_dataoffset;
    size_t minimum_start = reference_offset + sizeof(*reference);
    if (start < 0 || (uint64_t)start < minimum_start ||
        (uint64_t)start < fixed_fields_end ||
        (uint64_t)start > record_length ||
        reference->attr_length > record_length - (size_t)start) return 0;
    *payload_offset = (size_t)start;
    return 1;
}

static int payload_ranges_disjoint(size_t first_start, size_t first_length,
                                   size_t second_start, size_t second_length) {
    return !ranges_overlap(first_start, first_length, second_start, second_length);
}

static int probe_attrreference_bounds(void) {
    attrreference_t reference;
    size_t payload_offset = 0;
    memset(&reference, 0, sizeof(reference));
    reference.attr_dataoffset = (int32_t)sizeof(reference);
    reference.attr_length = 2;
    if (!attrref_payload_bounds(8, &reference, 64, 8, 16, &payload_offset) ||
        payload_offset != 8 + sizeof(reference)) return 1;
    if (attrref_payload_bounds(8, &reference, 64, 8, 20, &payload_offset)) return 1;
    reference.attr_dataoffset = 0;
    if (attrref_payload_bounds(8, &reference, 64, 8, 16, &payload_offset)) return 1;
    reference.attr_dataoffset = -1;
    if (attrref_payload_bounds(8, &reference, 64, 8, 16, &payload_offset)) return 1;
    reference.attr_dataoffset = (int32_t)sizeof(reference);
    reference.attr_length = 57;
    if (attrref_payload_bounds(8, &reference, 64, 64, 16, &payload_offset)) return 1;
    reference.attr_length = 0;
    if (attrref_payload_bounds(8, &reference, 64, 8, 16, &payload_offset)) return 1;

    reference.attr_dataoffset = (int32_t)sizeof(reference);
    reference.attr_length = 2;
    if (attrref_payload_bounds(8, &reference, 64, 8,
                               8 + sizeof(reference) + sizeof(uint32_t),
                               &payload_offset)) return 1;
    if (attrref_payload_bounds(8, &reference, 64, 8,
                               8 + sizeof(reference) + sizeof(uint32_t) +
                               sizeof(attrreference_t), &payload_offset)) return 1;

    size_t identity_fixed_end = 8 + sizeof(reference) + sizeof(fsid_t) +
                                sizeof(uint32_t) + sizeof(uint64_t) +
                                sizeof(uint64_t);
    if (attrref_payload_bounds(8, &reference, 128, 8,
                               identity_fixed_end, &payload_offset)) return 1;

    attrreference_t name_ref, path_ref;
    memset(&name_ref, 0, sizeof(name_ref));
    memset(&path_ref, 0, sizeof(path_ref));
    name_ref.attr_dataoffset = 20;
    name_ref.attr_length = 4;
    path_ref.attr_dataoffset = 8;
    path_ref.attr_length = 4;
    size_t name_start = 0, path_start = 0;
    size_t fixed_end = 8 + sizeof(name_ref) + sizeof(uint32_t) +
                       sizeof(path_ref);
    if (!attrref_payload_bounds(8, &name_ref, 64, 8, fixed_end, &name_start) ||
        !attrref_payload_bounds(20, &path_ref, 64, 8, fixed_end, &path_start) ||
        payload_ranges_disjoint(name_start, name_ref.attr_length,
                                path_start, path_ref.attr_length)) return 1;
    if (payload_ranges_disjoint(32, 8, 36, 4)) return 1;
    if (!payload_ranges_disjoint(32, 4, 36, 4)) return 1;
    puts("attrref_fixture fixed_field_overlap_rejected=1 sibling_payload_overlap_rejected=1 negative_rejected=1 overrun_rejected=1 empty_rejected=1");
    return 0;
}

static void dump_record(const unsigned char *record, size_t record_len) {
    uint32_t declared_len = 0;
    attribute_set_t returned;
    memcpy(&declared_len, record, sizeof(declared_len));
    if (declared_len != record_len ||
        record_len < sizeof(uint32_t) + sizeof(attribute_set_t)) {
        fprintf(stderr, "invalid record length: declared=%u available=%zu\\n",
                declared_len, record_len);
        exit(2);
    }

    memcpy(&returned, record + sizeof(uint32_t), sizeof(returned));
    size_t offset = sizeof(uint32_t) + sizeof(returned);
    uint32_t entry_error = 0;
    if (returned.commonattr & ATTR_CMN_ERROR) {
        if (offset > record_len || sizeof(entry_error) > record_len - offset) {
            fprintf(stderr, "truncated ATTR_CMN_ERROR\\n");
            exit(2);
        }
        memcpy(&entry_error, record + offset, sizeof(entry_error));
        offset += sizeof(entry_error);
    }

    char name[NAME_MAX * 3 + 1];
    name[0] = '\\0';
    attrreference_t name_ref;
    size_t name_reference_offset = 0;
    size_t name_start = 0;
    int has_name = (returned.commonattr & ATTR_CMN_NAME) != 0;
    if (has_name) {
        name_reference_offset = offset;
        if (offset > record_len || sizeof(name_ref) > record_len - offset) {
            fprintf(stderr, "truncated ATTR_CMN_NAME reference\\n");
            exit(2);
        }
        memcpy(&name_ref, record + offset, sizeof(name_ref));
        offset += sizeof(name_ref);
    }

    uint32_t flags = 0;
    int has_flags = (returned.commonattr & ATTR_CMN_FLAGS) != 0;
    size_t flags_offset = offset;
    if (has_flags) {
        if (offset > record_len || sizeof(flags) > record_len - offset) {
            fprintf(stderr, "truncated ATTR_CMN_FLAGS\\n");
            exit(2);
        }
        memcpy(&flags, record + offset, sizeof(flags));
        offset += sizeof(flags);
    }

    if (has_name) {
        if (!attrref_payload_bounds(name_reference_offset, &name_ref, record_len,
                                    sizeof(name), offset, &name_start)) {
            fprintf(stderr, "invalid/overlapping name payload\\n");
            exit(2);
        }
        const unsigned char *name_bytes = record + name_start;
        if (name_bytes[name_ref.attr_length - 1] != '\\0') {
            fprintf(stderr, "name is not NUL terminated\\n");
            exit(2);
        }
        memcpy(name, name_bytes, name_ref.attr_length);
    }

    if (strcmp(name, "Users") == 0 || strcmp(name, "Applications") == 0 ||
        strcmp(name, "Library") == 0 || strcmp(name, "System") == 0) {
        printf("entry=%s record_len=%u returned_common=0x%08x error=%u ",
               name, declared_len, returned.commonattr, entry_error);
        if (has_flags) {
            printf("flags=0x%08x flags_offset=%zu ", flags, flags_offset);
        } else {
            printf("flags=NOT_RETURNED ");
        }
        printf("raw=");
        size_t dump_len = record_len < 64 ? record_len : 64;
        for (size_t i = 0; i < dump_len; ++i) printf("%02x", record[i]);
        printf("\\n");
    }
}


static int same_fsid(fsid_t left, fsid_t right) {
    return left.val[0] == right.val[0] && left.val[1] == right.val[1];
}

static void print_fsid(const char *label, fsid_t value) {
    printf("%s=%d:%d", label, value.val[0], value.val[1]);
}

/*
 * getattrlistbulk documents that a firmlink directory entry's attributes are
 * those of the entry, not the target. Compare that metadata with the parent
 * directory and the opened target descriptor to test whether FSID/PARENTID
 * can identify a firmlink before opening its target.
 */
static int probe_bulk_entry_identity(void) {
    int rootfd = open("/", O_RDONLY | O_DIRECTORY | O_CLOEXEC);
    if (rootfd < 0) {
        printf("bulk_identity root_open_error=%d\n", errno);
        return 1;
    }

    struct stat root_stat;
    struct statfs root_fs;
    if (fstat(rootfd, &root_stat) != 0 || fstatfs(rootfd, &root_fs) != 0) {
        printf("bulk_identity root_metadata_error=%d\n", errno);
        close(rootfd);
        return 1;
    }

    struct attrlist attrs;
    memset(&attrs, 0, sizeof(attrs));
    attrs.bitmapcount = ATTR_BIT_MAP_COUNT;
    attrs.commonattr = ATTR_CMN_RETURNED_ATTRS | ATTR_CMN_NAME |
                       ATTR_CMN_FSID | ATTR_CMN_FLAGS |
                       ATTR_CMN_FILEID | ATTR_CMN_PARENTID |
                       ATTR_CMN_ERROR;

    unsigned char buffer[64 * 1024] __attribute__((aligned(8)));
    for (;;) {
        int count = getattrlistbulk(rootfd, &attrs, buffer, sizeof(buffer), 0);
        if (count < 0) {
            printf("bulk_identity getattrlistbulk_error=%d\n", errno);
            close(rootfd);
            return 1;
        }
        if (count == 0) {
            break;
        }

        size_t cursor = 0;
        for (int i = 0; i < count; ++i) {
            if (cursor + sizeof(uint32_t) + sizeof(attribute_set_t) > sizeof(buffer)) {
                printf("bulk_identity record_header_out_of_bounds\n");
                close(rootfd);
                return 1;
            }

            uint32_t record_len = 0;
            memcpy(&record_len, buffer + cursor, sizeof(record_len));
            if (record_len < sizeof(uint32_t) + sizeof(attribute_set_t) ||
                record_len > sizeof(buffer) - cursor) {
                printf("bulk_identity invalid_record_length=%u\n", record_len);
                close(rootfd);
                return 1;
            }

            const unsigned char *record = buffer + cursor;
            attribute_set_t returned;
            memcpy(&returned, record + sizeof(record_len), sizeof(returned));
            size_t offset = sizeof(record_len) + sizeof(returned);
            uint32_t entry_error = 0;
            if (returned.commonattr & ATTR_CMN_ERROR) {
                if (offset + sizeof(entry_error) > record_len) {
                    printf("bulk_identity truncated_error\n");
                    close(rootfd);
                    return 1;
                }
                memcpy(&entry_error, record + offset, sizeof(entry_error));
                offset += sizeof(entry_error);
            }
            if (entry_error != 0) {
                cursor += record_len;
                continue;
            }

            if (!(returned.commonattr & ATTR_CMN_NAME)) {
                printf("bulk_identity missing_name_attr\n");
                close(rootfd);
                return 1;
            }
            attrreference_t name_ref;
            if (offset + sizeof(name_ref) > record_len) {
                printf("bulk_identity truncated_name_ref\n");
                close(rootfd);
                return 1;
            }
            memcpy(&name_ref, record + offset, sizeof(name_ref));
            size_t name_start = 0;
            size_t fixed_fields_end = offset + sizeof(name_ref) +
                                      sizeof(fsid_t) + sizeof(uint32_t) +
                                      sizeof(uint64_t) + sizeof(uint64_t);
            if (fixed_fields_end > record_len ||
                !attrref_payload_bounds(offset, &name_ref, record_len,
                                        NAME_MAX + 1, fixed_fields_end, &name_start)) {
                printf("bulk_identity invalid_or_overlapping_name_ref\n");
                close(rootfd);
                return 1;
            }
            char name[NAME_MAX + 1];
            memcpy(name, record + (size_t)name_start, name_ref.attr_length);
            if (name[name_ref.attr_length - 1] != '\0') {
                printf("bulk_identity nonterminated_name\n");
                close(rootfd);
                return 1;
            }
            offset += sizeof(name_ref);

            fsid_t entry_fsid;
            uint32_t flags = 0;
            uint64_t fileid = 0;
            uint64_t parentid = 0;
            if (!(returned.commonattr & ATTR_CMN_FSID) ||
                !(returned.commonattr & ATTR_CMN_FLAGS) ||
                !(returned.commonattr & ATTR_CMN_FILEID) ||
                !(returned.commonattr & ATTR_CMN_PARENTID) ||
                offset + sizeof(entry_fsid) + sizeof(flags) +
                        sizeof(fileid) + sizeof(parentid) > record_len) {
                printf("bulk_identity missing_or_truncated_metadata name=%s\n", name);
                close(rootfd);
                return 1;
            }
            memcpy(&entry_fsid, record + offset, sizeof(entry_fsid));
            offset += sizeof(entry_fsid);
            memcpy(&flags, record + offset, sizeof(flags));
            offset += sizeof(flags);
            memcpy(&fileid, record + offset, sizeof(fileid));
            offset += sizeof(fileid);
            memcpy(&parentid, record + offset, sizeof(parentid));

            if (strcmp(name, "Users") == 0 ||
                strcmp(name, "Applications") == 0 ||
                strcmp(name, "Library") == 0) {
                int childfd = openat(rootfd, name,
                                     O_RDONLY | O_DIRECTORY | O_CLOEXEC | O_NOFOLLOW);
                if (childfd < 0) {
                    printf("bulk_identity name=%s open_target_error=%d\n", name, errno);
                    close(rootfd);
                    return 1;
                }
                struct stat child_stat;
                struct statfs child_fs;
                if (fstat(childfd, &child_stat) != 0 ||
                    fstatfs(childfd, &child_fs) != 0) {
                    printf("bulk_identity name=%s target_metadata_error=%d\n", name, errno);
                    close(childfd);
                    close(rootfd);
                    return 1;
                }

                printf("bulk_identity name=%s root_ino=%llu entry_fileid=%llu "
                       "entry_parentid=%llu target_ino=%llu flags=0x%08x ",
                       name, (unsigned long long)root_stat.st_ino,
                       (unsigned long long)fileid,
                       (unsigned long long)parentid,
                       (unsigned long long)child_stat.st_ino, flags);
                print_fsid("root_fsid", root_fs.f_fsid);
                printf(" ");
                print_fsid("entry_fsid", entry_fsid);
                printf(" ");
                print_fsid("target_fsid", child_fs.f_fsid);
                printf(" parent_matches_root=%s entry_fsid_matches_root=%s "
                       "entry_fsid_matches_target=%s\n",
                       parentid == (uint64_t)root_stat.st_ino ? "yes" : "no",
                       same_fsid(entry_fsid, root_fs.f_fsid) ? "yes" : "no",
                       same_fsid(entry_fsid, child_fs.f_fsid) ? "yes" : "no");
                close(childfd);
            }

            cursor += record_len;
        }
    }

    close(rootfd);
    return 0;
}

#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Wdeprecated-declarations"
static int probe_bulk_symlink_vs_directory(void) {
    char template[] = "/tmp/loco-bulk-alias-XXXXXX";
    char *root = mkdtemp(template);
    if (root == NULL) {
        printf("bulk_alias mkdtemp_error=%d\n", errno);
        return 1;
    }

    char ordinary[PATH_MAX];
    char alias[PATH_MAX];
    if (snprintf(ordinary, sizeof(ordinary), "%s/ordinary", root) >= (int)sizeof(ordinary) ||
        snprintf(alias, sizeof(alias), "%s/alias", root) >= (int)sizeof(alias)) {
        rmdir(root);
        return 1;
    }
    if (mkdir(ordinary, 0700) != 0 || symlink("ordinary", alias) != 0) {
        int error = errno;
        unlink(alias);
        rmdir(ordinary);
        rmdir(root);
        printf("bulk_alias setup_error=%d\n", error);
        return 1;
    }

    int dirfd = open(root, O_RDONLY | O_DIRECTORY | O_CLOEXEC);
    if (dirfd < 0) {
        int error = errno;
        unlink(alias);
        rmdir(ordinary);
        rmdir(root);
        printf("bulk_alias root_open_error=%d\n", error);
        return 1;
    }

    struct attrlist attrs;
    memset(&attrs, 0, sizeof(attrs));
    attrs.bitmapcount = ATTR_BIT_MAP_COUNT;
    attrs.commonattr = ATTR_CMN_RETURNED_ATTRS | ATTR_CMN_NAME | ATTR_CMN_FLAGS;
    attrs.forkattr = ATTR_CMNEXT_NOFIRMLINKPATH;
    unsigned char buffer[16 * 1024] __attribute__((aligned(8)));
    int seen_ordinary = 0;
    int seen_alias = 0;

    for (;;) {
        int count = getattrlistbulk(dirfd, &attrs, buffer, sizeof(buffer),
                                    FSOPT_ATTR_CMN_EXTENDED);
        if (count < 0) {
            int error = errno;
            close(dirfd);
            unlink(alias);
            rmdir(ordinary);
            rmdir(root);
            printf("bulk_alias enumerate_error=%d\n", error);
            return 1;
        }
        if (count == 0) break;

        size_t cursor = 0;
        for (int i = 0; i < count; ++i) {
            uint32_t record_len = 0;
            attribute_set_t returned;
            if (cursor + sizeof(record_len) + sizeof(returned) > sizeof(buffer)) {
                close(dirfd);
                unlink(alias);
                rmdir(ordinary);
                rmdir(root);
                return 1;
            }
            memcpy(&record_len, buffer + cursor, sizeof(record_len));
            if (record_len < sizeof(record_len) + sizeof(returned) ||
                record_len > sizeof(buffer) - cursor) {
                close(dirfd);
                unlink(alias);
                rmdir(ordinary);
                rmdir(root);
                return 1;
            }
            const unsigned char *record = buffer + cursor;
            memcpy(&returned, record + sizeof(record_len), sizeof(returned));
            size_t offset = sizeof(record_len) + sizeof(returned);
            if (!(returned.commonattr & ATTR_CMN_NAME) ||
                !(returned.forkattr & ATTR_CMNEXT_NOFIRMLINKPATH)) {
                cursor += record_len;
                continue;
            }
            attrreference_t name_ref;
            if (offset > record_len || sizeof(name_ref) > record_len - offset) {
                close(dirfd);
                unlink(alias);
                rmdir(ordinary);
                rmdir(root);
                return 1;
            }
            memcpy(&name_ref, record + offset, sizeof(name_ref));
            size_t name_start = 0;
            size_t fixed_fields_end = offset + sizeof(name_ref) +
                                      sizeof(uint32_t) + sizeof(attrreference_t);
            if (!(returned.commonattr & ATTR_CMN_FLAGS) ||
                fixed_fields_end > record_len ||
                !attrref_payload_bounds(offset, &name_ref, record_len,
                                        NAME_MAX + 1, fixed_fields_end, &name_start)) {
                close(dirfd);
                unlink(alias);
                rmdir(ordinary);
                rmdir(root);
                return 1;
            }
            char name[NAME_MAX + 1];
            memcpy(name, record + (size_t)name_start, name_ref.attr_length);
            if (name[name_ref.attr_length - 1] != '\0') {
                close(dirfd);
                unlink(alias);
                rmdir(ordinary);
                rmdir(root);
                return 1;
            }
            offset += sizeof(name_ref);
            if (returned.commonattr & ATTR_CMN_FLAGS) offset += sizeof(uint32_t);
            attrreference_t path_ref;
            memcpy(&path_ref, record + offset, sizeof(path_ref));
            size_t path_start = 0;
            if (!attrref_payload_bounds(offset, &path_ref, record_len,
                                        PATH_MAX, fixed_fields_end, &path_start) ||
                !payload_ranges_disjoint(name_start, name_ref.attr_length,
                                         path_start, path_ref.attr_length) ||
                record[path_start + path_ref.attr_length - 1] != '\\0') {
                close(dirfd);
                unlink(alias);
                rmdir(ordinary);
                rmdir(root);
                return 1;
            }

            if (strcmp(name, "ordinary") == 0 || strcmp(name, "alias") == 0) {
                struct stat st;
                if (fstatat(dirfd, name, &st, AT_SYMLINK_NOFOLLOW) != 0) {
                    close(dirfd);
                    unlink(alias);
                    rmdir(ordinary);
                    rmdir(root);
                    return 1;
                }
                printf("bulk_alias name=%s nofirmlink_path=%s lstat_is_symlink=%s mode=0%o\n",
                       name, (const char *)(record + (size_t)path_start),
                       S_ISLNK(st.st_mode) ? "yes" : "no", (unsigned int)st.st_mode);
                if (strcmp(name, "ordinary") == 0) seen_ordinary = 1;
                else seen_alias = 1;
            }
            cursor += record_len;
        }
    }

    close(dirfd);
    unlink(alias);
    rmdir(ordinary);
    rmdir(root);
    return seen_ordinary && seen_alias ? 0 : 1;
}

static int probe_bulk_extended_nofirmlink_paths(void) {
    int dirfd = open("/", O_RDONLY | O_DIRECTORY | O_CLOEXEC);
    if (dirfd < 0) {
        printf("bulk_extended root_open_error=%d\n", errno);
        return 1;
    }

    struct attrlist attrs;
    memset(&attrs, 0, sizeof(attrs));
    attrs.bitmapcount = ATTR_BIT_MAP_COUNT;
    attrs.commonattr = ATTR_CMN_RETURNED_ATTRS | ATTR_CMN_NAME | ATTR_CMN_FLAGS;
    attrs.forkattr = ATTR_CMNEXT_NOFIRMLINKPATH;

    unsigned char buffer[64 * 1024] __attribute__((aligned(8)));
    int found = 0;
    int normal_found = 0;
    for (;;) {
        int count = getattrlistbulk(dirfd, &attrs, buffer, sizeof(buffer),
                                    FSOPT_ATTR_CMN_EXTENDED);
        if (count < 0) {
            printf("bulk_extended error=%d\n", errno);
            close(dirfd);
            return 1;
        }
        if (count == 0) break;

        size_t cursor = 0;
        for (int i = 0; i < count; ++i) {
            if (cursor + sizeof(uint32_t) + sizeof(attribute_set_t) > sizeof(buffer)) {
                printf("bulk_extended truncated_header\n");
                close(dirfd);
                return 1;
            }
            uint32_t record_len = 0;
            attribute_set_t returned;
            memcpy(&record_len, buffer + cursor, sizeof(record_len));
            if (record_len < sizeof(uint32_t) + sizeof(returned) ||
                record_len > sizeof(buffer) - cursor) {
                printf("bulk_extended invalid_record_length=%u\n", record_len);
                close(dirfd);
                return 1;
            }
            const unsigned char *record = buffer + cursor;
            memcpy(&returned, record + sizeof(record_len), sizeof(returned));
            size_t offset = sizeof(record_len) + sizeof(returned);
            if (!(returned.commonattr & ATTR_CMN_NAME) ||
                !(returned.forkattr & ATTR_CMNEXT_NOFIRMLINKPATH)) {
                cursor += record_len;
                continue;
            }

            attrreference_t name_ref;
            if (offset + sizeof(name_ref) > record_len) {
                printf("bulk_extended truncated_name_ref\n");
                close(dirfd);
                return 1;
            }
            memcpy(&name_ref, record + offset, sizeof(name_ref));
            size_t name_start = 0;
            size_t fixed_fields_end = offset + sizeof(name_ref) +
                                      sizeof(uint32_t) + sizeof(attrreference_t);
            if (!(returned.commonattr & ATTR_CMN_FLAGS) ||
                fixed_fields_end > record_len ||
                !attrref_payload_bounds(offset, &name_ref, record_len,
                                        NAME_MAX + 1, fixed_fields_end, &name_start)) {
                printf("bulk_extended invalid_or_overlapping_name_ref\n");
                close(dirfd);
                return 1;
            }
            char name[NAME_MAX + 1];
            memcpy(name, record + (size_t)name_start, name_ref.attr_length);
            if (name[name_ref.attr_length - 1] != '\0') {
                printf("bulk_extended unterminated_name\n");
                close(dirfd);
                return 1;
            }
            offset += sizeof(name_ref);

            if (returned.commonattr & ATTR_CMN_FLAGS) {
                if (offset + sizeof(uint32_t) > record_len) {
                    printf("bulk_extended truncated_flags\n");
                    close(dirfd);
                    return 1;
                }
                offset += sizeof(uint32_t);
            }

            attrreference_t path_ref;
            if (offset + sizeof(path_ref) > record_len) {
                printf("bulk_extended truncated_path_ref name=%s\n", name);
                close(dirfd);
                return 1;
            }
            memcpy(&path_ref, record + offset, sizeof(path_ref));
            size_t path_start = 0;
            if (!attrref_payload_bounds(offset, &path_ref, record_len,
                                        PATH_MAX, fixed_fields_end, &path_start) ||
                !payload_ranges_disjoint(name_start, name_ref.attr_length,
                                         path_start, path_ref.attr_length) ||
                record[path_start + path_ref.attr_length - 1] != '\\0') {
                printf("bulk_extended invalid_path_ref name=%s\n", name);
                close(dirfd);
                return 1;
            }

            const char *expected_path = NULL;
            int mapped_entry = 0;
            if (strcmp(name, "Users") == 0) {
                expected_path = "/System/Volumes/Data/Users";
                mapped_entry = 1;
            } else if (strcmp(name, "Applications") == 0) {
                expected_path = "/System/Volumes/Data/Applications";
                mapped_entry = 1;
            } else if (strcmp(name, "Library") == 0) {
                expected_path = "/System/Volumes/Data/Library";
                mapped_entry = 1;
            } else if (strcmp(name, "private") == 0) {
                expected_path = "/System/Volumes/Data/private";
                mapped_entry = 1;
            } else if (strcmp(name, "System") == 0 ||
                       strcmp(name, "usr") == 0) {
                expected_path = name[0] == 'S' ? "/System" : "/usr";
            }
            if (expected_path != NULL) {
                uint32_t flags = 0;
                size_t flags_offset = sizeof(record_len) + sizeof(returned) +
                                      sizeof(name_ref);
                memcpy(&flags, record + flags_offset, sizeof(flags));
                const char *resolved_path = (const char *)(record + (size_t)path_start);
                printf("bulk_extended name=%s flags=0x%08x nofirmlink_path=%s expected=%s match=%s\n",
                       name, flags, resolved_path, expected_path,
                       strcmp(resolved_path, expected_path) == 0 ? "yes" : "no");
                if (strcmp(resolved_path, expected_path) != 0) {
                    close(dirfd);
                    return 1;
                }
                if (mapped_entry) {
                    found++;
                } else {
                    normal_found++;
                }
            }
            cursor += record_len;
        }
    }

    close(dirfd);
    printf("bulk_extended mapped_entries_found=%d normal_entries_found=%d\n", found, normal_found);
    return found == 4 && normal_found == 2 ? 0 : 1;
}

static int probe_extended_nofirmlink_path_at(int rootfd, const char *path, const char *expected_path, uint64_t lookup_options) {
    struct attrlist attrs;
    memset(&attrs, 0, sizeof(attrs));
    attrs.bitmapcount = ATTR_BIT_MAP_COUNT;
    attrs.commonattr = ATTR_CMN_RETURNED_ATTRS | ATTR_CMN_FLAGS;
    attrs.forkattr = ATTR_CMNEXT_NOFIRMLINKPATH;

    unsigned char buffer[PATH_MAX + 512] __attribute__((aligned(8)));
    memset(buffer, 0, sizeof(buffer));
    if (getattrlistat(rootfd, path, &attrs, buffer, sizeof(buffer),
                      FSOPT_ATTR_CMN_EXTENDED | lookup_options) != 0) {
        printf("extended_nofirmlink path=%s error=%d\n", path, errno);
        return 1;
    }

    uint32_t record_len = 0;
    attribute_set_t returned;
    memcpy(&record_len, buffer, sizeof(record_len));
    memcpy(&returned, buffer + sizeof(record_len), sizeof(returned));
    size_t offset = sizeof(record_len) + sizeof(returned);
    if (!(returned.commonattr & ATTR_CMN_FLAGS) ||
        !(returned.forkattr & ATTR_CMNEXT_NOFIRMLINKPATH) ||
        record_len < offset + sizeof(uint32_t) + sizeof(attrreference_t) ||
        record_len > sizeof(buffer)) {
        printf("extended_nofirmlink path=%s missing_attrs returned_common=0x%08x "
               "returned_extended=0x%08x length=%u\n",
               path, returned.commonattr, returned.forkattr, record_len);
        return 1;
    }

    uint32_t flags = 0;
    memcpy(&flags, buffer + offset, sizeof(flags));
    offset += sizeof(flags);
    attrreference_t path_ref;
    memcpy(&path_ref, buffer + offset, sizeof(path_ref));
    size_t path_start = 0;
    size_t fixed_fields_end = offset + sizeof(path_ref);
    if (fixed_fields_end > record_len ||
        !attrref_payload_bounds(offset, &path_ref, record_len,
                                PATH_MAX, fixed_fields_end, &path_start) ||
        buffer[path_start + path_ref.attr_length - 1] != '\\0') {
        printf("extended_nofirmlink path=%s invalid_path_ref\n", path);
        return 1;
    }

    const char *resolved_path = (char *)(buffer + (size_t)path_start);
    int matches = expected_path == NULL || strcmp(resolved_path, expected_path) == 0;
    printf("extended_nofirmlink path=%s flags=0x%08x resolved_path=%s expected=%s match=%s "
           "path_bytes=%u lookup_options=0x%llx\n",
           path, flags, resolved_path, expected_path == NULL ? "(unspecified)" : expected_path,
           matches ? "yes" : "no", path_ref.attr_length,
           (unsigned long long)lookup_options);
    return matches ? 0 : 1;
}

static int probe_getdirentriesattr_firmlink_flags(void) {
    int dirfd = open("/", O_RDONLY | O_DIRECTORY | O_CLOEXEC);
    if (dirfd < 0) {
        printf("getdirentriesattr root_open_error=%d\n", errno);
        return 1;
    }

    struct attrlist attrs;
    memset(&attrs, 0, sizeof(attrs));
    attrs.bitmapcount = ATTR_BIT_MAP_COUNT;
    attrs.commonattr = ATTR_CMN_RETURNED_ATTRS | ATTR_CMN_NAME | ATTR_CMN_FLAGS;

    unsigned char buffer[64 * 1024] __attribute__((aligned(8)));
    unsigned int basep = 0;
    unsigned int state = 0;
    unsigned int count = 128;
    int done = 0;
    int found = 0;
    do {
        count = 128;
        done = getdirentriesattr(dirfd, &attrs, buffer, sizeof(buffer),
                                 &count, &basep, &state, 0);
        if (done < 0) {
            int error = errno;
            printf("getdirentriesattr error=%d%s\n", error,
                   error == ENOTSUP ? " unsupported_on_volume" : "");
            close(dirfd);
            return error == ENOTSUP ? 0 : 1;
        }

        size_t cursor = 0;
        for (unsigned int i = 0; i < count; ++i) {
            if (cursor + sizeof(uint32_t) + sizeof(attribute_set_t) > sizeof(buffer)) {
                printf("getdirentriesattr record_header_out_of_bounds\n");
                close(dirfd);
                return 1;
            }
            uint32_t record_len = 0;
            memcpy(&record_len, buffer + cursor, sizeof(record_len));
            if (record_len < sizeof(uint32_t) + sizeof(attribute_set_t) ||
                record_len > sizeof(buffer) - cursor) {
                printf("getdirentriesattr invalid_record_length=%u\n", record_len);
                close(dirfd);
                return 1;
            }

            const unsigned char *record = buffer + cursor;
            attribute_set_t returned;
            memcpy(&returned, record + sizeof(record_len), sizeof(returned));
            size_t offset = sizeof(record_len) + sizeof(returned);
            if (!(returned.commonattr & ATTR_CMN_NAME) ||
                !(returned.commonattr & ATTR_CMN_FLAGS) ||
                offset + sizeof(attrreference_t) + sizeof(uint32_t) > record_len) {
                printf("getdirentriesattr required_attrs_missing returned=0x%08x\n",
                       returned.commonattr);
                close(dirfd);
                return 1;
            }

            attrreference_t name_ref;
            memcpy(&name_ref, record + offset, sizeof(name_ref));
            size_t name_start = 0;
            size_t fixed_fields_end = offset + sizeof(name_ref) + sizeof(uint32_t);
            if (fixed_fields_end > record_len ||
                !attrref_payload_bounds(offset, &name_ref, record_len,
                                        NAME_MAX + 1, fixed_fields_end, &name_start)) {
                printf("getdirentriesattr invalid_or_overlapping_name_ref\n");
                close(dirfd);
                return 1;
            }
            char name[NAME_MAX + 1];
            memcpy(name, record + (size_t)name_start, name_ref.attr_length);
            if (name[name_ref.attr_length - 1] != '\0') {
                printf("getdirentriesattr nonterminated_name\n");
                close(dirfd);
                return 1;
            }

            uint32_t flags = 0;
            memcpy(&flags, record + offset + sizeof(name_ref), sizeof(flags));
            if (strcmp(name, "Users") == 0 ||
                strcmp(name, "Applications") == 0 ||
                strcmp(name, "Library") == 0) {
                printf("getdirentriesattr name=%s flags=0x%08x firmlink=%s\n",
                       name, flags,
                       (flags & SF_FIRMLINK) != 0 ? "yes" : "no");
                found++;
            }
            cursor += record_len;
        }
    } while (!done && count > 0);

    printf("getdirentriesattr completed=%s mapped_entries_found=%d\n",
           done ? "yes" : "no", found);
    close(dirfd);
    return found == 3 ? 0 : 1;
}
#pragma clang diagnostic pop

static int capture_descriptor_paths(int fd, const char *label,
                                      char visible_path[MAXPATHLEN],
                                      char nofirmlink_path[MAXPATHLEN]) {
    memset(visible_path, 0, MAXPATHLEN);
    if (fcntl(fd, F_GETPATH, visible_path) != 0 ||
        memchr(visible_path, '\0', MAXPATHLEN) == NULL) {
        if (label != NULL) printf("fcntl_getpath label=%s error=%d\n", label, errno);
        return 1;
    }
    if (label != NULL) printf("fcntl_getpath label=%s path=%s\n", label, visible_path);

#if defined(F_GETPATH_NOFIRMLINK)
    memset(nofirmlink_path, 0, MAXPATHLEN);
    if (fcntl(fd, F_GETPATH_NOFIRMLINK, nofirmlink_path) != 0 ||
        memchr(nofirmlink_path, '\0', MAXPATHLEN) == NULL) {
        if (label != NULL) printf("fcntl_getpath_nofirmlink label=%s error=%d\n", label, errno);
        return 1;
    }
    if (label != NULL) printf("fcntl_getpath_nofirmlink label=%s path=%s\n",
                              label, nofirmlink_path);
    return 0;
#else
    (void)nofirmlink_path;
    if (label != NULL) printf("fcntl_getpath_nofirmlink label=%s unavailable_in_sdk\n", label);
    return 2;
#endif
}

static void print_descriptor_paths(int fd, const char *label) {
    char visible_path[MAXPATHLEN];
    char nofirmlink_path[MAXPATHLEN];
    (void)capture_descriptor_paths(fd, label, visible_path, nofirmlink_path);
}

static int has_suffix(const char *value, const char *suffix) {
    size_t value_len = strlen(value);
    size_t suffix_len = strlen(suffix);
    return value_len >= suffix_len &&
           strcmp(value + value_len - suffix_len, suffix) == 0;
}

static int same_fsid(fsid_t left, fsid_t right);
static void print_fsid(const char *label, fsid_t value);

static void print_path_api_flags(int rootfd, const char *path) {
    // Compare path-based stat flags with getattrlist results. Firmlinks are not
    // POSIX symlinks, so AT_SYMLINK_NOFOLLOW is diagnostic only, not a boundary.
    struct stat path_stat;
    if (fstatat(rootfd, path, &path_stat, AT_SYMLINK_NOFOLLOW) == 0) {
        printf("fstatat_nofollow path=%s mode=0%o is_symlink=%s st_flags=0x%08x st_dev=%llu st_ino=%llu\n",
               path, (unsigned int)path_stat.st_mode,
               S_ISLNK(path_stat.st_mode) ? "yes" : "no",
               (unsigned int)path_stat.st_flags,
               (unsigned long long)path_stat.st_dev,
               (unsigned long long)path_stat.st_ino);
    } else {
        printf("fstatat_nofollow path=%s error=%d\n", path, errno);
    }
    if (fstatat(rootfd, path, &path_stat, 0) == 0) {
        printf("fstatat_follow path=%s mode=0%o is_symlink=%s st_flags=0x%08x st_dev=%llu st_ino=%llu\n",
               path, (unsigned int)path_stat.st_mode,
               S_ISLNK(path_stat.st_mode) ? "yes" : "no",
               (unsigned int)path_stat.st_flags,
               (unsigned long long)path_stat.st_dev,
               (unsigned long long)path_stat.st_ino);
    } else {
        printf("fstatat_follow path=%s error=%d\n", path, errno);
    }

    struct attrlist attrs;
    memset(&attrs, 0, sizeof(attrs));
    attrs.bitmapcount = ATTR_BIT_MAP_COUNT;
    attrs.commonattr = ATTR_CMN_RETURNED_ATTRS | ATTR_CMN_FSID | ATTR_CMN_FLAGS |
                       ATTR_CMN_FILEID | ATTR_CMN_PARENTID;
    attrs.dirattr = ATTR_DIR_MOUNTSTATUS;

    unsigned char buffer[256] __attribute__((aligned(8)));
    int result = getattrlistat(rootfd, path, &attrs, buffer, sizeof(buffer),
                               FSOPT_NOFOLLOW_ANY | FSOPT_RESOLVE_BENEATH);
    if (result != 0) {
        printf("getattrlistat path=%s options=NOFOLLOW_ANY|RESOLVE_BENEATH error=%d\n",
               path, errno);
        return;
    }

    uint32_t length = 0;
    attribute_set_t returned;
    memcpy(&length, buffer, sizeof(length));
    if (length < sizeof(length) + sizeof(returned) ||
        length > sizeof(buffer)) {
        printf("getattrlistat path=%s malformed_length=%u\n", path, length);
        return;
    }
    memcpy(&returned, buffer + sizeof(length), sizeof(returned));
    if ((returned.commonattr & ATTR_CMN_FLAGS) == 0 ||
        length < sizeof(length) + sizeof(returned) + sizeof(uint32_t)) {
        printf("getattrlistat path=%s flags=NOT_RETURNED returned=0x%08x\n",
               path, returned.commonattr);
        return;
    }
    size_t identity_offset = sizeof(length) + sizeof(returned);
    fsid_t entry_fsid;
    uint32_t flags = 0;
    uint64_t entry_fileid = 0;
    uint64_t entry_parentid = 0;
    if ((returned.commonattr & (ATTR_CMN_FSID | ATTR_CMN_FLAGS |
                                ATTR_CMN_FILEID | ATTR_CMN_PARENTID)) !=
        (ATTR_CMN_FSID | ATTR_CMN_FLAGS | ATTR_CMN_FILEID | ATTR_CMN_PARENTID) ||
        length < identity_offset + sizeof(entry_fsid) + sizeof(flags) +
                 sizeof(entry_fileid) + sizeof(entry_parentid)) {
        printf("getattrlistat path=%s identity_attrs_missing returned=0x%08x length=%u\n",
               path, returned.commonattr, length);
        return;
    }
    memcpy(&entry_fsid, buffer + identity_offset, sizeof(entry_fsid));
    identity_offset += sizeof(entry_fsid);
    memcpy(&flags, buffer + identity_offset, sizeof(flags));
    identity_offset += sizeof(flags);
    memcpy(&entry_fileid, buffer + identity_offset, sizeof(entry_fileid));
    identity_offset += sizeof(entry_fileid);
    memcpy(&entry_parentid, buffer + identity_offset, sizeof(entry_parentid));
    identity_offset += sizeof(entry_parentid);
    uint32_t dir_mountstatus = 0;
    if (returned.dirattr & ATTR_DIR_MOUNTSTATUS) {
        if (length < identity_offset + sizeof(dir_mountstatus)) {
            printf("getattrlistat path=%s truncated_dir_mountstatus length=%u\n", path, length);
            return;
        }
        memcpy(&dir_mountstatus, buffer + identity_offset, sizeof(dir_mountstatus));
    }
    printf("getattrlistat path=%s options=NOFOLLOW_ANY|RESOLVE_BENEATH flags=0x%08x "
           "dir_mountstatus=0x%08x returned_common=0x%08x returned_dir=0x%08x\n",
           path, flags, dir_mountstatus, returned.commonattr, returned.dirattr);

    struct stat root_stat;
    struct statfs root_fs;
    if (fstat(rootfd, &root_stat) == 0 && fstatfs(rootfd, &root_fs) == 0) {
        printf("getattrlistat_entry_metadata path=%s root_ino=%llu entry_fileid=%llu "
               "entry_parentid=%llu flags=0x%08x ",
               path, (unsigned long long)root_stat.st_ino,
               (unsigned long long)entry_fileid,
               (unsigned long long)entry_parentid, flags);
        print_fsid("root_fsid", root_fs.f_fsid);
        printf(" ");
        print_fsid("entry_fsid", entry_fsid);
        printf(" parent_matches_root=%s\n",
               entry_parentid == (uint64_t)root_stat.st_ino ? "yes" : "no");
    }

    int childfd = openat(rootfd, path, O_RDONLY | O_DIRECTORY | O_CLOEXEC | O_NOFOLLOW);
    if (childfd < 0) {
        printf("openat path=%s O_NOFOLLOW error=%d\n", path, errno);
        return;
    }
    print_descriptor_paths(childfd, path);

    struct stat handle_stat;
    struct statfs child_fs;
    if (fstat(childfd, &handle_stat) == 0 && fstatfs(childfd, &child_fs) == 0) {
        printf("getattrlistat_target_metadata path=%s target_ino=%llu ",
               path, (unsigned long long)handle_stat.st_ino);
        print_fsid("target_fsid", child_fs.f_fsid);
        printf(" entry_fsid_matches_target=%s\n",
               same_fsid(entry_fsid, child_fs.f_fsid) ? "yes" : "no");
    }
    if (fstat(childfd, &handle_stat) == 0) {
        printf("fstat_handle path=%s st_flags=0x%08x st_dev=%llu st_ino=%llu\n",
               path, (unsigned int)handle_stat.st_flags,
               (unsigned long long)handle_stat.st_dev,
               (unsigned long long)handle_stat.st_ino);
    } else {
        printf("fstat_handle path=%s error=%d\n", path, errno);
    }

    memset(&attrs, 0, sizeof(attrs));
    attrs.bitmapcount = ATTR_BIT_MAP_COUNT;
    attrs.commonattr = ATTR_CMN_RETURNED_ATTRS | ATTR_CMN_FLAGS;
    memset(buffer, 0, sizeof(buffer));
    result = fgetattrlist(childfd, &attrs, buffer, sizeof(buffer), 0);
    if (result != 0) {
        printf("fgetattrlist path=%s error=%d\n", path, errno);
    } else {
        memcpy(&length, buffer, sizeof(length));
        if (length >= sizeof(length) + sizeof(returned) + sizeof(uint32_t) &&
            length <= sizeof(buffer)) {
            memcpy(&returned, buffer + sizeof(length), sizeof(returned));
            memcpy(&flags, buffer + sizeof(length) + sizeof(returned), sizeof(flags));
            printf("fgetattrlist path=%s flags=0x%08x returned=0x%08x\n",
                   path, flags, returned.commonattr);
        } else {
            printf("fgetattrlist path=%s malformed_length=%u\n", path, length);
        }
    }
    close(childfd);
}

struct rename_race_context {
    char left[MAXPATHLEN];
    char right[MAXPATHLEN];
    int iterations;
    pthread_mutex_t mutex;
    pthread_cond_t condition;
    int writer_started;
    int reader_started;
    int writer_active;
    int overlap_observations;
    int writer_error;
    int writer_errno;
};

static void *rename_race_writer(void *opaque) {
    struct rename_race_context *context = opaque;
    pthread_mutex_lock(&context->mutex);
    context->writer_started = 1;
    pthread_cond_broadcast(&context->condition);
    while (!context->reader_started) {
        pthread_cond_wait(&context->condition, &context->mutex);
    }
    pthread_mutex_unlock(&context->mutex);

    for (int i = 0; i < context->iterations; ++i) {
        if (rename(context->left, context->right) != 0) {
            int error = errno;
            pthread_mutex_lock(&context->mutex);
            context->writer_error = 1;
            context->writer_errno = error;
            pthread_cond_broadcast(&context->condition);
            pthread_mutex_unlock(&context->mutex);
            break;
        }
        if (i == 0) {
            pthread_mutex_lock(&context->mutex);
            context->writer_active = 1;
            pthread_cond_broadcast(&context->condition);
            while (context->overlap_observations == 0) {
                pthread_cond_wait(&context->condition, &context->mutex);
            }
            pthread_mutex_unlock(&context->mutex);
        }
        sched_yield();
        if (rename(context->right, context->left) != 0) {
            int error = errno;
            pthread_mutex_lock(&context->mutex);
            context->writer_error = 1;
            context->writer_errno = error;
            pthread_cond_broadcast(&context->condition);
            pthread_mutex_unlock(&context->mutex);
            break;
        }
        sched_yield();
    }

    pthread_mutex_lock(&context->mutex);
    context->writer_active = 0;
    pthread_cond_broadcast(&context->condition);
    pthread_mutex_unlock(&context->mutex);
    return NULL;
}

static int is_exact_rename_path(const char *value, const char *left_path,
                                 const char *right_path) {
    return strcmp(value, left_path) == 0 || strcmp(value, right_path) == 0;
}

static int probe_concurrent_rename_paths(void) {
    struct rename_race_context context;
    memset(&context, 0, sizeof(context));
    context.iterations = 2000;

    char root[] = "/tmp/loco-fcntl-race-XXXXXX";
    if (mkdtemp(root) == NULL) {
        printf("rename_race setup_error=%d\n", errno);
        return 1;
    }
    char resolved_root[MAXPATHLEN];
    if (realpath(root, resolved_root) == NULL ||
        snprintf(context.left, sizeof(context.left), "%s/left", resolved_root) >=
            (int)sizeof(context.left) ||
        snprintf(context.right, sizeof(context.right), "%s/right", resolved_root) >=
            (int)sizeof(context.right)) {
        printf("rename_race path_overflow\n");
        rmdir(root);
        return 1;
    }
    if (mkdir(context.left, 0700) != 0) {
        printf("rename_race mkdir_error=%d\n", errno);
        rmdir(root);
        return 1;
    }

    int fd = open(context.left, O_RDONLY | O_DIRECTORY | O_CLOEXEC | O_NOFOLLOW);
    if (fd < 0) {
        printf("rename_race open_error=%d\n", errno);
        rmdir(context.left);
        rmdir(root);
        return 1;
    }

    struct stat before;
    if (fstat(fd, &before) != 0) {
        printf("rename_race fstat_before_error=%d\n", errno);
        close(fd);
        rmdir(context.left);
        rmdir(root);
        return 1;
    }

    int mutex_error = pthread_mutex_init(&context.mutex, NULL);
    if (mutex_error != 0) {
        printf("rename_race mutex_init_error=%d\\n", mutex_error);
        close(fd);
        rmdir(context.left);
        rmdir(root);
        return 1;
    }
    int condition_error = pthread_cond_init(&context.condition, NULL);
    if (condition_error != 0) {
        printf("rename_race condition_init_error=%d\\n", condition_error);
        pthread_mutex_destroy(&context.mutex);
        close(fd);
        rmdir(context.left);
        rmdir(root);
        return 1;
    }

    pthread_t writer;
    int thread_error = pthread_create(&writer, NULL, rename_race_writer, &context);
    if (thread_error != 0) {
        printf("rename_race pthread_create_error=%d\n", thread_error);
        pthread_cond_destroy(&context.condition);
        pthread_mutex_destroy(&context.mutex);
        close(fd);
        rmdir(context.left);
        rmdir(root);
        return 1;
    }

    pthread_mutex_lock(&context.mutex);
    while (!context.writer_started) {
        pthread_cond_wait(&context.condition, &context.mutex);
    }
    context.reader_started = 1;
    pthread_cond_broadcast(&context.condition);
    pthread_mutex_unlock(&context.mutex);

    int path_errors = 0;
    int unexpected_paths = 0;
    char visible_path[MAXPATHLEN];
    char nofirmlink_path[MAXPATHLEN];
    pthread_mutex_lock(&context.mutex);
    while (!context.writer_active && context.writer_error == 0) {
        pthread_cond_wait(&context.condition, &context.mutex);
    }
    pthread_mutex_unlock(&context.mutex);

    for (int i = 0; i < context.iterations * 2; ++i) {
        pthread_mutex_lock(&context.mutex);
        int writer_active = context.writer_active;
        if (writer_active) {
            if (capture_descriptor_paths(fd, NULL, visible_path, nofirmlink_path) != 0) {
                ++path_errors;
            } else if (!is_exact_rename_path(visible_path, context.left, context.right) ||
                       !is_exact_rename_path(nofirmlink_path, context.left, context.right)) {
                ++unexpected_paths;
            }
            context.overlap_observations++;
            pthread_cond_broadcast(&context.condition);
        }
        pthread_mutex_unlock(&context.mutex);

        if (!writer_active) {
            if (capture_descriptor_paths(fd, NULL, visible_path, nofirmlink_path) != 0) {
                ++path_errors;
            } else if (!is_exact_rename_path(visible_path, context.left, context.right) ||
                       !is_exact_rename_path(nofirmlink_path, context.left, context.right)) {
                ++unexpected_paths;
            }
        }
        sched_yield();
    }

    int join_error = pthread_join(writer, NULL);
    pthread_cond_destroy(&context.condition);
    pthread_mutex_destroy(&context.mutex);
    struct stat after;
    int fstat_error = fstat(fd, &after);
    int identity_same = fstat_error == 0 &&
                        before.st_dev == after.st_dev &&
                        before.st_ino == after.st_ino;
    printf("rename_race iterations=%d path_errors=%d unexpected_paths=%d "
           "overlap_observations=%d writer_error=%d writer_errno=%d join_error=%d identity_same=%s\n",
           context.iterations * 2, path_errors, unexpected_paths,
           context.overlap_observations, context.writer_error,
           context.writer_errno, join_error, identity_same ? "yes" : "no");

    close(fd);
    int cleanup_error = 0;
    if (rmdir(context.left) != 0 && errno != ENOENT) cleanup_error = errno;
    if (rmdir(context.right) != 0 && errno != ENOENT && cleanup_error == 0) cleanup_error = errno;
    if (rmdir(root) != 0 && cleanup_error == 0) cleanup_error = errno;

    return path_errors == 0 && unexpected_paths == 0 &&
           context.overlap_observations > 0 &&
           context.writer_error == 0 && join_error == 0 &&
           identity_same && cleanup_error == 0 ? 0 : 1;
}

static int probe_renamed_open_directory(void) {
    char root[] = "/tmp/loco-fcntl-rename-XXXXXX";
    if (mkdtemp(root) == NULL) {
        printf("rename_probe setup_error=%d\n", errno);
        return 1;
    }

    char original[MAXPATHLEN];
    char moved[MAXPATHLEN];
    if (snprintf(original, sizeof(original), "%s/before", root) >= (int)sizeof(original) ||
        snprintf(moved, sizeof(moved), "%s/after", root) >= (int)sizeof(moved)) {
        printf("rename_probe path_overflow\n");
        rmdir(root);
        return 1;
    }
    if (mkdir(original, 0700) != 0) {
        printf("rename_probe mkdir_error=%d\n", errno);
        rmdir(root);
        return 1;
    }

    int fd = open(original, O_RDONLY | O_DIRECTORY | O_CLOEXEC | O_NOFOLLOW);
    if (fd < 0) {
        printf("rename_probe open_error=%d\n", errno);
        rmdir(original);
        rmdir(root);
        return 1;
    }

    struct stat opened_before;
    if (fstat(fd, &opened_before) != 0) {
        printf("rename_probe fstat_before_error=%d\n", errno);
        close(fd);
        rmdir(original);
        rmdir(root);
        return 1;
    }

    char visible_path[MAXPATHLEN];
    char nofirmlink_path[MAXPATHLEN];
    if (capture_descriptor_paths(fd, "rename_before", visible_path,
                                 nofirmlink_path) != 0 ||
        !has_suffix(visible_path, "/before") ||
        !has_suffix(nofirmlink_path, "/before")) {
        printf("rename_probe initial_path_mismatch\n");
        close(fd);
        rmdir(original);
        rmdir(root);
        return 1;
    }

    if (rename(original, moved) != 0) {
        printf("rename_probe rename_error=%d\n", errno);
        close(fd);
        rmdir(original);
        rmdir(root);
        return 1;
    }
    if (mkdir(original, 0700) != 0) {
        printf("rename_probe replacement_mkdir_error=%d\n", errno);
        close(fd);
        rmdir(moved);
        rmdir(root);
        return 1;
    }

    struct stat opened_after;
    if (fstat(fd, &opened_after) != 0) {
        printf("rename_probe fstat_after_error=%d\n", errno);
        close(fd);
        rmdir(original);
        rmdir(moved);
        rmdir(root);
        return 1;
    }
    int retained_identity_same =
        opened_before.st_dev == opened_after.st_dev &&
        opened_before.st_ino == opened_after.st_ino;
    printf("rename_probe retained_identity_same=%s\n",
           retained_identity_same ? "yes" : "no");
    if (!retained_identity_same ||
        capture_descriptor_paths(fd, "rename_after_replacement", visible_path,
                                 nofirmlink_path) != 0 ||
        !has_suffix(visible_path, "/after") ||
        !has_suffix(nofirmlink_path, "/after")) {
        printf("rename_probe retained_path_not_updated\n");
        close(fd);
        rmdir(original);
        rmdir(moved);
        rmdir(root);
        return 1;
    }

    int replacement_fd = open(original, O_RDONLY | O_DIRECTORY | O_CLOEXEC | O_NOFOLLOW);
    if (replacement_fd < 0) {
        printf("rename_probe replacement_open_error=%d\n", errno);
        close(fd);
        rmdir(original);
        rmdir(moved);
        rmdir(root);
        return 1;
    }
    if (capture_descriptor_paths(replacement_fd, "replacement_at_old_name",
                                 visible_path, nofirmlink_path) != 0 ||
        !has_suffix(visible_path, "/before") ||
        !has_suffix(nofirmlink_path, "/before")) {
        printf("rename_probe replacement_path_mismatch\n");
        close(replacement_fd);
        close(fd);
        rmdir(original);
        rmdir(moved);
        rmdir(root);
        return 1;
    }

    struct stat replacement_stat;
    if (fstat(replacement_fd, &replacement_stat) != 0) {
        printf("rename_probe replacement_fstat_error=%d\n", errno);
        close(replacement_fd);
        close(fd);
        rmdir(original);
        rmdir(moved);
        rmdir(root);
        return 1;
    }
    int replacement_identity_distinct =
        opened_after.st_dev != replacement_stat.st_dev ||
        opened_after.st_ino != replacement_stat.st_ino;
    printf("rename_probe replacement_identity_distinct=%s\n",
           replacement_identity_distinct ? "yes" : "no");
    if (!replacement_identity_distinct) {
        close(replacement_fd);
        close(fd);
        rmdir(original);
        rmdir(moved);
        rmdir(root);
        return 1;
    }

    close(replacement_fd);
    close(fd);
    if (rmdir(original) != 0 || rmdir(moved) != 0 || rmdir(root) != 0) {
        printf("rename_probe cleanup_error=%d\n", errno);
        return 1;
    }
    return 0;
}

int main(void) {
    if (probe_attrreference_bounds() != 0) {
        fprintf(stderr, "attrref_fixture failed\\n");
        return 6;
    }

    struct attrlist attrs;
    memset(&attrs, 0, sizeof(attrs));
    attrs.bitmapcount = ATTR_BIT_MAP_COUNT;
    attrs.commonattr = ATTR_CMN_RETURNED_ATTRS | ATTR_CMN_NAME |
                       ATTR_CMN_FLAGS | ATTR_CMN_ERROR;

    int dirfd = open("/", O_RDONLY | O_CLOEXEC);
    if (dirfd < 0) {
        perror("open(/)");
        return 1;
    }

    print_descriptor_paths(dirfd, "/");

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

    if (probe_renamed_open_directory() != 0 ||
        probe_concurrent_rename_paths() != 0) {
        close(dirfd);
        return 3;
    }

    if (probe_bulk_entry_identity() != 0) {
        close(dirfd);
        return 4;
    }
    if (probe_bulk_extended_nofirmlink_paths() != 0 ||
        probe_bulk_symlink_vs_directory() != 0) {
        close(dirfd);
        return 5;
    }
    if (probe_extended_nofirmlink_path_at(dirfd, ".", "/", FSOPT_RESOLVE_BENEATH) != 0 ||
        probe_extended_nofirmlink_path_at(dirfd, "Users", "/System/Volumes/Data/Users", FSOPT_RESOLVE_BENEATH) != 0 ||
        probe_extended_nofirmlink_path_at(dirfd, "Applications", "/System/Volumes/Data/Applications", FSOPT_RESOLVE_BENEATH) != 0 ||
        probe_extended_nofirmlink_path_at(dirfd, "Library", "/System/Volumes/Data/Library", FSOPT_RESOLVE_BENEATH) != 0 ||
        probe_extended_nofirmlink_path_at(dirfd, "System", "/System", FSOPT_RESOLVE_BENEATH) != 0 ||
        probe_extended_nofirmlink_path_at(dirfd, "usr", "/usr", FSOPT_RESOLVE_BENEATH) != 0 ||
        probe_extended_nofirmlink_path_at(dirfd, "private", NULL, FSOPT_NOFOLLOW_ANY | FSOPT_RESOLVE_BENEATH) != 0) {
        close(dirfd);
        return 5;
    }
    if (probe_getdirentriesattr_firmlink_flags() != 0) {
        close(dirfd);
        return 5;
    }
    close(dirfd);
    return 0;
}
