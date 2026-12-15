/*
 * Focused synthetic tests for returned ATTR_CMN_FLAGS decoding.
 * This includes the diagnostic probe source; no host filesystem metadata is used.
 */
#define main firmlink_record_probe_main
#include "macos-firmlink-record-probe.c"
#undef main

static void require(int condition, const char *message) {
    if (!condition) {
        fprintf(stderr, "FAIL %s\n", message);
        exit(1);
    }
    printf("PASS %s\n", message);
}

static void test_bulk_record_boundaries(void) {
    require(bulk_record_boundary_valid(0, 60, 1),
            "an unpadded final record may end at its payload boundary");
    require(!bulk_record_boundary_valid(0, 60, 0),
            "an unpadded non-final record must be rejected");
    require(bulk_record_boundary_valid(64, 64, 0),
            "an aligned non-final record must preserve the next start");
    require(!bulk_record_boundary_valid(4, 64, 1),
            "an unaligned record start must be rejected");
}

int main(void) {
    test_bulk_record_boundaries();
    const size_t header_size = sizeof(uint32_t) + sizeof(attribute_set_t);
    unsigned char buffer[sizeof(uint32_t) + sizeof(attribute_set_t) + sizeof(uint32_t)] = {0};
    uint32_t length = (uint32_t)sizeof(buffer);
    uint32_t flags = 0;
    const uint32_t expected_flags = 0x00100000u;
    attribute_set_t returned = {0};
    attribute_set_t actual = {0};

    returned.commonattr = ATTR_CMN_FLAGS;
    memcpy(buffer, &length, sizeof(length));
    memcpy(buffer + sizeof(length), &returned, sizeof(returned));
    memcpy(buffer + header_size, &expected_flags, sizeof(expected_flags));
    require(read_returned_flags(buffer, sizeof(buffer), &actual, &flags) == 1 &&
            flags == expected_flags,
            "returned ATTR_CMN_FLAGS is decoded");

    returned.commonattr = 0;
    memcpy(buffer + sizeof(length), &returned, sizeof(returned));
    flags = 0xdeadbeefu;
    require(read_returned_flags(buffer, sizeof(buffer), &actual, &flags) == 0 &&
            flags == 0xdeadbeefu,
            "omitted ATTR_CMN_FLAGS is not read and output remains unchanged");

    returned.commonattr = ATTR_CMN_FLAGS;
    memcpy(buffer + sizeof(length), &returned, sizeof(returned));
    length = (uint32_t)(header_size + sizeof(uint16_t));
    memcpy(buffer, &length, sizeof(length));
    require(read_returned_flags(buffer, sizeof(buffer), &actual, &flags) == -1,
            "truncated returned ATTR_CMN_FLAGS is rejected");

    length = (uint32_t)(header_size - 1);
    memcpy(buffer, &length, sizeof(length));
    require(read_returned_flags(buffer, sizeof(buffer), &actual, &flags) == -1,
            "truncated returned-attribute header is rejected");

    require(should_probe_descriptor_after_path_result(0, 1) == 1,
            "descriptor query follows a valid path-API result");
    require(should_probe_descriptor_after_path_result(0, 0) == 1,
            "descriptor query follows an omitted path-API attribute");
    require(should_probe_descriptor_after_path_result(-1, -1) == 1,
            "descriptor query follows a path-API syscall error");
    require(should_probe_descriptor_after_path_result(0, -1) == 0,
            "malformed successful path-API data stops the diagnostic sample");

    puts("All focused returned-flags fixtures passed.");
    return 0;
}
