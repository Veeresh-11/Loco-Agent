/*
 * Synthetic tests for Darwin getattrlist attrreference bounds and alignment.
 * The production probe is included so tests exercise the exact shared helper.
 */
#define main nested_firmlink_probe_main
#include "macos-firmlink-record-probe.c"
#undef main

static void require(int condition, const char *message) {
    if (!condition) {
        fprintf(stderr, "FAIL: %s\n", message);
        exit(1);
    }
}

static attrreference_t make_reference(int32_t offset, uint32_t length) {
    attrreference_t reference;
    reference.attr_dataoffset = offset;
    reference.attr_length = length;
    return reference;
}

int main(void) {
    size_t start = 0, end = 0;
    const size_t record_len = 1024;
    const size_t reference_offset = 24;

    require(attr_reference_range_is_valid(
                record_len, reference_offset,
                make_reference(16, MAX_DARWIN_NAME_BYTES),
                2, MAX_DARWIN_NAME_BYTES, &start, &end),
            "maximum Darwin UTF-8 name payload must be accepted");
    require(start == 40 && end == 40 + MAX_DARWIN_NAME_BYTES,
            "valid name payload range must be exact");
    puts("PASS maximum Darwin UTF-8 name payload");

    require(!attr_reference_range_is_valid(
                record_len, reference_offset,
                make_reference(16, MAX_DARWIN_NAME_BYTES + 1),
                2, MAX_DARWIN_NAME_BYTES, &start, &end),
            "oversized name payload must be rejected");
    puts("PASS oversized name payload rejected");

    require(!attr_reference_range_is_valid(
                record_len, reference_offset + 1,
                make_reference(16, 8), 2, PATH_MAX, &start, &end),
            "misaligned reference field must be rejected");
    puts("PASS misaligned reference field rejected");

    require(!attr_reference_range_is_valid(
                record_len, reference_offset,
                make_reference(17, 8), 2, PATH_MAX, &start, &end),
            "misaligned payload start must be rejected");
    puts("PASS misaligned payload start rejected");

    require(!attr_reference_range_is_valid(
                record_len, reference_offset,
                make_reference(0, 8), 2, PATH_MAX, &start, &end),
            "payload overlapping its reference must be rejected");
    puts("PASS overlapping payload rejected");

    require(!attr_reference_range_is_valid(
                48, reference_offset,
                make_reference(16, 16), 2, PATH_MAX, &start, &end),
            "payload extending past record end must be rejected");
    puts("PASS out-of-bounds payload rejected");

    puts("All nested firmlink attrreference tests passed.");
    return 0;
}
