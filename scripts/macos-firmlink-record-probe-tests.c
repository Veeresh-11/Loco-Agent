/*
 * Synthetic record tests for the macOS getattrlistbulk diagnostic parser.
 * The fixtures are byte buffers; no host filesystem layout is consulted.
 */
#define main firmlink_record_probe_main
#include "macos-firmlink-record-probe.c"
#undef main

#include <sys/wait.h>

typedef struct {
    unsigned char *bytes;
    size_t length;
    size_t name_reference_offset;
    size_t path_reference_offset;
    size_t name_payload_offset;
    size_t path_payload_offset;
} fixture_t;

static size_t align4(size_t value) {
    return (value + 3u) & ~(size_t)3u;
}

static size_t align8(size_t value) {
    return (value + 7u) & ~(size_t)7u;
}

static fixture_t make_fixture(const unsigned char *name, size_t name_length,
                              const unsigned char *path, size_t path_length,
                              int include_error, uint32_t entry_error) {
    fixture_t f = {0};
    const size_t header = sizeof(uint32_t) + sizeof(attribute_set_t);
    const size_t error_size = include_error ? sizeof(uint32_t) : 0;
    const size_t reference_size = sizeof(attrreference_t);
    const size_t flags_offset = header + error_size + reference_size;
    f.name_reference_offset = header + error_size;
    f.path_reference_offset = flags_offset + sizeof(uint32_t);
    f.name_payload_offset = f.path_reference_offset + reference_size;
    f.path_payload_offset = align4(f.name_payload_offset + name_length);
    f.length = align8(f.path_payload_offset + path_length);
    f.bytes = calloc(1, f.length);
    if (f.bytes == NULL) {
        perror("calloc");
        exit(1);
    }

    uint32_t record_length = (uint32_t)f.length;
    memcpy(f.bytes, &record_length, sizeof(record_length));

    attribute_set_t returned;
    memset(&returned, 0, sizeof(returned));
    returned.commonattr = ATTR_CMN_NAME | ATTR_CMN_FLAGS |
                          (include_error ? ATTR_CMN_ERROR : 0);
    returned.forkattr = ATTR_CMNEXT_NOFIRMLINKPATH;
    memcpy(f.bytes + sizeof(uint32_t), &returned, sizeof(returned));

    if (include_error) {
        memcpy(f.bytes + header, &entry_error, sizeof(entry_error));
    }

    attrreference_t name_reference = {
        .attr_dataoffset = (int32_t)(f.name_payload_offset - f.name_reference_offset),
        .attr_length = (uint32_t)name_length
    };
    attrreference_t path_reference = {
        .attr_dataoffset = (int32_t)(f.path_payload_offset - f.path_reference_offset),
        .attr_length = (uint32_t)path_length
    };
    memcpy(f.bytes + f.name_reference_offset, &name_reference, sizeof(name_reference));
    memcpy(f.bytes + flags_offset, &(uint32_t){0x00100000u}, sizeof(uint32_t));
    memcpy(f.bytes + f.path_reference_offset, &path_reference, sizeof(path_reference));
    memcpy(f.bytes + f.name_payload_offset, name, name_length);
    memcpy(f.bytes + f.path_payload_offset, path, path_length);
    return f;
}

static void free_fixture(fixture_t *f) {
    free(f->bytes);
    memset(f, 0, sizeof(*f));
}

static attrreference_t read_reference(const fixture_t *f, size_t offset) {
    attrreference_t reference;
    memcpy(&reference, f->bytes + offset, sizeof(reference));
    return reference;
}

static void write_reference(fixture_t *f, size_t offset, attrreference_t reference) {
    memcpy(f->bytes + offset, &reference, sizeof(reference));
}

static void set_returned_attributes(fixture_t *f, uint32_t common, uint32_t fork) {
    attribute_set_t returned;
    memcpy(&returned, f->bytes + sizeof(uint32_t), sizeof(returned));
    returned.commonattr = common;
    returned.forkattr = fork;
    memcpy(f->bytes + sizeof(uint32_t), &returned, sizeof(returned));
}

static int parser_exit_code(const unsigned char *record, size_t length) {
    pid_t child = fork();
    if (child < 0) {
        perror("fork");
        exit(1);
    }
    if (child == 0) {
        int null_fd = open("/dev/null", O_WRONLY);
        if (null_fd >= 0) {
            (void)dup2(null_fd, STDOUT_FILENO);
            (void)dup2(null_fd, STDERR_FILENO);
            close(null_fd);
        }
        dump_record(record, length);
        _exit(0);
    }

    int status = 0;
    if (waitpid(child, &status, 0) != child || !WIFEXITED(status)) {
        return -1;
    }
    return WEXITSTATUS(status);
}

static int bulk_parser_exit_code(const unsigned char *buffer, size_t length,
                                   int count) {
    pid_t child = fork();
    if (child < 0) { perror("fork"); exit(1); }
    if (child == 0) {
        int null_fd = open("/dev/null", O_WRONLY);
        if (null_fd >= 0) {
            (void)dup2(null_fd, STDOUT_FILENO);
            (void)dup2(null_fd, STDERR_FILENO);
            close(null_fd);
        }
        dump_bulk_records(buffer, length, count);
        _exit(0);
    }
    int status = 0;
    if (waitpid(child, &status, 0) != child || !WIFEXITED(status)) return -1;
    return WEXITSTATUS(status);
}

static void expect_bulk_case(const char *label, const unsigned char *buffer,
                             size_t length, int count, int expected_exit) {
    int actual = bulk_parser_exit_code(buffer, length, count);
    if (actual != expected_exit) {
        fprintf(stderr, "FAIL %s: expected exit %d, got %d\n",
                label, expected_exit, actual);
        exit(1);
    }
    printf("PASS %s\n", label);
}

static void expect_case(const char *label, const unsigned char *record,
                        size_t length, int expected_exit) {
    int actual = parser_exit_code(record, length);
    if (actual != expected_exit) {
        fprintf(stderr, "FAIL %s: expected exit %d, got %d\n",
                label, expected_exit, actual);
        exit(1);
    }
    printf("PASS %s\n", label);
}

static void test_descriptor_probe_continues_after_path_api_error(void) {
    if (should_probe_descriptor_after_path_result(0, 0) != 1 ||
        should_probe_descriptor_after_path_result(0, 1) != 1 ||
        should_probe_descriptor_after_path_result(0, -1) != 0 ||
        should_probe_descriptor_after_path_result(-1, -1) != 1) {
        fprintf(stderr, "FAIL descriptor probe continuation policy\n");
        exit(1);
    }
    puts("PASS descriptor probe continues after path API error or omitted flags");
}

static void test_read_returned_flags(void) {
    const size_t header = sizeof(uint32_t) + sizeof(attribute_set_t);
    unsigned char buffer[sizeof(uint32_t) + sizeof(attribute_set_t) + sizeof(uint32_t)] = {0};
    uint32_t length = (uint32_t)sizeof(buffer), flags = 0, expected = 0x00100000u;
    attribute_set_t returned = {0}, actual = {0};
    returned.commonattr = ATTR_CMN_FLAGS;
    memcpy(buffer, &length, sizeof(length));
    memcpy(buffer + sizeof(length), &returned, sizeof(returned));
    memcpy(buffer + header, &expected, sizeof(expected));
    if (read_returned_flags(buffer, sizeof(buffer), &actual, &flags) != 1 || flags != expected) {
        fprintf(stderr, "FAIL returned flags extraction\\n"); exit(1);
    }
    puts("PASS returned ATTR_CMN_FLAGS is extracted");
    returned.commonattr = 0;
    memcpy(buffer + sizeof(length), &returned, sizeof(returned));
    flags = 0xdeadbeefu;
    if (read_returned_flags(buffer, sizeof(buffer), &actual, &flags) != 0 || flags != 0xdeadbeefu) {
        fprintf(stderr, "FAIL omitted returned flags handling\\n"); exit(1);
    }
    puts("PASS omitted ATTR_CMN_FLAGS is not read");
    returned.commonattr = ATTR_CMN_FLAGS;
    memcpy(buffer + sizeof(length), &returned, sizeof(returned));
    length = (uint32_t)(header + sizeof(uint16_t));
    memcpy(buffer, &length, sizeof(length));
    if (read_returned_flags(buffer, sizeof(buffer), &actual, &flags) != -1) {
        fprintf(stderr, "FAIL truncated returned flags handling\\n"); exit(1);
    }
    puts("PASS truncated returned flags field rejected");
}

static void test_bulk_record_framing_predicate(void) {
    if (!bulk_record_boundary_valid(0, 8, 16, 0) ||
        bulk_record_boundary_valid(0, 7, 16, 0) ||
        bulk_record_boundary_valid(4, 8, 8, 1) ||
        bulk_record_boundary_valid(0, 7, 8, 1) ||
        !bulk_record_boundary_valid(0, 7, 7, 1) ||
        bulk_record_boundary_valid(0, 9, 8, 1)) {
        fprintf(stderr, "FAIL conditional bulk record 8-byte framing predicate\\n");
        exit(1);
    }
    puts("PASS conditional bulk record framing and final padding capacity");
}

int main(void) {
    test_bulk_record_framing_predicate();
    test_read_returned_flags();
    test_descriptor_probe_continues_after_path_api_error();
    static const unsigned char valid_name[] = "System";
    static const unsigned char valid_path[] = "/SystemX";
    static const unsigned char no_nul_name[] = {'S','y','s','t','e','m'};
    static const unsigned char no_nul_path[] = {'/','S','y','s','t','e','m'};

    fixture_t f = make_fixture(valid_name, sizeof(valid_name),
                               valid_path, sizeof(valid_path), 1, 0);
    expect_case("valid record with ATTR_CMN_ERROR", f.bytes, f.length, 0);
    free_fixture(&f);

    f = make_fixture(valid_name, sizeof(valid_name), valid_path,
                     sizeof(valid_path), 0, 0);
    expect_case("valid record without optional ATTR_CMN_ERROR", f.bytes, f.length, 0);
    expect_case("truncated record", f.bytes, f.length - 1, 2);

    uint32_t wrong_length = (uint32_t)(f.length + 4);
    memcpy(f.bytes, &wrong_length, sizeof(wrong_length));
    expect_case("declared length mismatch", f.bytes, f.length, 2);
    free_fixture(&f);

    f = make_fixture(valid_name, sizeof(valid_name), valid_path,
                     sizeof(valid_path), 1, 0);
    set_returned_attributes(&f, ATTR_CMN_FLAGS | ATTR_CMN_ERROR,
                            ATTR_CMNEXT_NOFIRMLINKPATH);
    expect_case("missing ATTR_CMN_NAME", f.bytes, f.length, 2);
    set_returned_attributes(&f, ATTR_CMN_NAME | ATTR_CMN_FLAGS | ATTR_CMN_ERROR, 0);
    expect_case("missing no-firmlink path attribute", f.bytes, f.length, 2);
    set_returned_attributes(&f, ATTR_CMN_NAME | ATTR_CMN_ERROR,
                            ATTR_CMNEXT_NOFIRMLINKPATH);
    expect_case("missing ATTR_CMN_FLAGS", f.bytes, f.length, 2);
    free_fixture(&f);

    f = make_fixture(valid_name, sizeof(valid_name), valid_path,
                     sizeof(valid_path), 1, 7);
    expect_case("nonzero per-entry error", f.bytes, f.length, 2);
    free_fixture(&f);

    f = make_fixture(valid_name, sizeof(valid_name), valid_path,
                     sizeof(valid_path), 1, 0);
    attrreference_t reference = read_reference(&f, f.name_reference_offset);
    reference.attr_dataoffset += 1;
    write_reference(&f, f.name_reference_offset, reference);
    expect_case("unaligned name payload", f.bytes, f.length, 2);
    free_fixture(&f);

    f = make_fixture(valid_name, sizeof(valid_name), valid_path,
                     sizeof(valid_path), 1, 0);
    reference = read_reference(&f, f.name_reference_offset);
    reference.attr_dataoffset = -(int32_t)(f.name_reference_offset + 1u);
    write_reference(&f, f.name_reference_offset, reference);
    expect_case("negative computed name payload offset", f.bytes, f.length, 2);
    free_fixture(&f);

    f = make_fixture(valid_name, sizeof(valid_name), valid_path,
                     sizeof(valid_path), 1, 0);
    reference = read_reference(&f, f.name_reference_offset);
    reference.attr_dataoffset = INT32_MAX;
    write_reference(&f, f.name_reference_offset, reference);
    expect_case("maximum positive name reference offset", f.bytes, f.length, 2);
    free_fixture(&f);

    f = make_fixture(valid_name, sizeof(valid_name), valid_path,
                     sizeof(valid_path), 1, 0);
    reference = read_reference(&f, f.name_reference_offset);
    reference.attr_length = UINT32_MAX;
    write_reference(&f, f.name_reference_offset, reference);
    expect_case("oversized name payload length", f.bytes, f.length, 2);
    free_fixture(&f);

    f = make_fixture(valid_name, sizeof(valid_name), valid_path,
                     sizeof(valid_path), 1, 0);
    reference = read_reference(&f, f.name_reference_offset);
    reference.attr_dataoffset = (int32_t)(f.path_reference_offset -
                                          f.name_reference_offset);
    reference.attr_length = 2;
    write_reference(&f, f.name_reference_offset, reference);
    f.bytes[f.path_reference_offset] = 'X';
    f.bytes[f.path_reference_offset + 1] = '\0';
    expect_case("name payload overlaps later fixed field", f.bytes, f.length, 2);
    free_fixture(&f);

    f = make_fixture(valid_name, sizeof(valid_name), valid_path,
                     sizeof(valid_path), 1, 0);
    reference = read_reference(&f, f.name_reference_offset);
    reference.attr_length = 2;
    reference.attr_dataoffset = (int32_t)(f.name_payload_offset -
                                          f.name_reference_offset);
    write_reference(&f, f.name_reference_offset, reference);
    attrreference_t path_reference = read_reference(&f, f.path_reference_offset);
    path_reference.attr_dataoffset = (int32_t)(f.name_payload_offset -
                                               f.path_reference_offset);
    path_reference.attr_length = 2;
    write_reference(&f, f.path_reference_offset, path_reference);
    f.bytes[f.name_payload_offset] = '/';
    f.bytes[f.name_payload_offset + 1] = '\0';
    expect_case("name and path payload overlap", f.bytes, f.length, 2);
    free_fixture(&f);

    static const unsigned char embedded_name[] = {'S','y','s','\0','t','e','m','\0'};
    f = make_fixture(embedded_name, sizeof(embedded_name), valid_path,
                     sizeof(valid_path), 1, 0);
    expect_case("embedded NUL in name", f.bytes, f.length, 2);
    free_fixture(&f);

    static const unsigned char embedded_path[] = {'/','S','y','s','\0','t','e','m','\0'};
    f = make_fixture(valid_name, sizeof(valid_name), embedded_path,
                     sizeof(embedded_path), 1, 0);
    expect_case("embedded NUL in path", f.bytes, f.length, 2);
    free_fixture(&f);

    static const unsigned char relative_path[] = "System";
    f = make_fixture(valid_name, sizeof(valid_name), relative_path,
                     sizeof(relative_path), 1, 0);
    expect_case("relative no-firmlink path", f.bytes, f.length, 2);
    free_fixture(&f);

    f = make_fixture(valid_name, sizeof(valid_name), valid_path,
                     sizeof(valid_path), 1, 0);
    path_reference = read_reference(&f, f.path_reference_offset);
    path_reference.attr_dataoffset += 1;
    write_reference(&f, f.path_reference_offset, path_reference);
    expect_case("unaligned path payload", f.bytes, f.length, 2);
    free_fixture(&f);

    f = make_fixture(valid_name, sizeof(valid_name), valid_path,
                     sizeof(valid_path), 1, 0);
    path_reference = read_reference(&f, f.path_reference_offset);
    path_reference.attr_dataoffset = -(int32_t)(f.path_reference_offset + 1u);
    write_reference(&f, f.path_reference_offset, path_reference);
    expect_case("negative computed path payload offset", f.bytes, f.length, 2);
    free_fixture(&f);

    f = make_fixture(valid_name, sizeof(valid_name), valid_path,
                     sizeof(valid_path), 1, 0);
    path_reference = read_reference(&f, f.path_reference_offset);
    path_reference.attr_dataoffset = INT32_MAX;
    write_reference(&f, f.path_reference_offset, path_reference);
    expect_case("maximum positive path reference offset", f.bytes, f.length, 2);
    free_fixture(&f);

    f = make_fixture(valid_name, sizeof(valid_name), valid_path,
                     sizeof(valid_path), 1, 0);
    path_reference = read_reference(&f, f.path_reference_offset);
    path_reference.attr_length = UINT32_MAX;
    write_reference(&f, f.path_reference_offset, path_reference);
    expect_case("oversized path payload length", f.bytes, f.length, 2);
    free_fixture(&f);

    {
        const size_t header = sizeof(uint32_t) + sizeof(attribute_set_t);
        const size_t truncated_length = header + sizeof(uint16_t);
        unsigned char *truncated = calloc(1, truncated_length);
        uint32_t declared_length = (uint32_t)truncated_length;
        attribute_set_t returned = {0};
        returned.commonattr = ATTR_CMN_NAME | ATTR_CMN_FLAGS | ATTR_CMN_ERROR;
        returned.forkattr = ATTR_CMNEXT_NOFIRMLINKPATH;
        memcpy(truncated, &declared_length, sizeof(declared_length));
        memcpy(truncated + sizeof(uint32_t), &returned, sizeof(returned));
        expect_case("truncated optional ATTR_CMN_ERROR field",
                    truncated, truncated_length, 2);
        free(truncated);
    }

    {
        const size_t header = sizeof(uint32_t) + sizeof(attribute_set_t);
        const size_t truncated_length = header + sizeof(attrreference_t) - 1u;
        unsigned char *truncated = calloc(1, truncated_length);
        uint32_t declared_length = (uint32_t)truncated_length;
        attribute_set_t returned = {0};
        returned.commonattr = ATTR_CMN_NAME | ATTR_CMN_FLAGS;
        returned.forkattr = ATTR_CMNEXT_NOFIRMLINKPATH;
        memcpy(truncated, &declared_length, sizeof(declared_length));
        memcpy(truncated + sizeof(uint32_t), &returned, sizeof(returned));
        expect_case("truncated name attrreference fixed field",
                    truncated, truncated_length, 2);
        free(truncated);
    }

    f = make_fixture(valid_name, sizeof(valid_name), valid_path,
                     sizeof(valid_path), 1, 0);
    {
        fixture_t second = make_fixture(valid_name, sizeof(valid_name), valid_path,
                                        sizeof(valid_path), 1, 0);
        size_t combined_length = f.length + second.length;
        unsigned char *combined = malloc(combined_length);
        if (combined == NULL) { perror("malloc"); exit(1); }
        memcpy(combined, f.bytes, f.length);
        memcpy(combined + f.length, second.bytes, second.length);
        expect_bulk_case("two concatenated valid bulk records",
                         combined, combined_length, 2, 0);

        /* A final record may omit trailing 8-byte framing padding. */
        {
            size_t final_length = f.path_payload_offset + sizeof(valid_path);
            uint32_t final_record_length = (uint32_t)final_length;
            uint32_t padded_record_length = (uint32_t)f.length;
            memcpy(f.bytes, &final_record_length, sizeof(final_record_length));
            expect_bulk_case("reject unpadded final record when padding fits",
                             f.bytes, f.length, 1, 2);
            expect_bulk_case("accept unpadded final record when padding cannot fit",
                             f.bytes, final_length, 1, 0);
            memcpy(f.bytes, &padded_record_length, sizeof(padded_record_length));
        }

        /* The same unpadded length is invalid when another record follows. */
        {
            uint32_t unaligned_nonfinal_length = (uint32_t)(f.length - 1u);
            memcpy(combined, &unaligned_nonfinal_length,
                   sizeof(unaligned_nonfinal_length));
            expect_bulk_case("reject unaligned non-final bulk record length",
                             combined, combined_length, 2, 2);
            uint32_t padded_record_length = (uint32_t)f.length;
            memcpy(combined, &padded_record_length, sizeof(padded_record_length));
        }

        expect_bulk_case("bulk count exceeds available records",
                         combined, combined_length, 3, 2);
        expect_bulk_case("bulk count zero", combined, combined_length, 0, 0);
        free(combined);
        free_fixture(&second);
    }
    {
        uint32_t too_short = 1;
        memcpy(f.bytes, &too_short, sizeof(too_short));
        expect_bulk_case("bulk record shorter than fixed header",
                         f.bytes, f.length, 1, 2);
    }
    free_fixture(&f);

    f = make_fixture(valid_name, sizeof(valid_name), valid_path,
                     sizeof(valid_path), 1, 0);
    {
        uint32_t beyond_buffer = (uint32_t)(f.length + 1u);
        memcpy(f.bytes, &beyond_buffer, sizeof(beyond_buffer));
        expect_bulk_case("bulk record length exceeds remaining buffer",
                         f.bytes, f.length, 1, 2);
    }
    free_fixture(&f);

    f = make_fixture(valid_name, sizeof(valid_name), no_nul_path,
                     sizeof(no_nul_path), 1, 0);
    expect_case("unterminated path", f.bytes, f.length, 2);
    free_fixture(&f);

    f = make_fixture(no_nul_name, sizeof(no_nul_name), valid_path,
                     sizeof(valid_path), 1, 0);
    expect_case("unterminated name", f.bytes, f.length, 2);
    free_fixture(&f);

    puts("All synthetic macOS bulk-record parser fixtures passed.");
    return 0;
}
