/*
 * Synthetic tests for returned-attribute handling in the macOS diagnostic probe.
 * No host filesystem layout or native firmlink fixture is required.
 */
#define main firmlink_record_probe_main
#include "macos-firmlink-record-probe.c"
#undef main

static void fail(const char *message) {
    fprintf(stderr, "FAIL: %s\n", message);
    exit(1);
}

static void test_returned_flags(void) {
    const size_t header = sizeof(uint32_t) + sizeof(attribute_set_t);
    unsigned char buffer[sizeof(uint32_t) + sizeof(attribute_set_t) + sizeof(uint32_t)] = {0};
    uint32_t length = (uint32_t)sizeof(buffer);
    uint32_t expected_flags = 0x00100000u;
    uint32_t flags = 0;
    attribute_set_t returned = {0}, actual = {0};

    returned.commonattr = ATTR_CMN_FLAGS;
    memcpy(buffer, &length, sizeof(length));
    memcpy(buffer + sizeof(length), &returned, sizeof(returned));
    memcpy(buffer + header, &expected_flags, sizeof(expected_flags));
    if (read_returned_flags(buffer, sizeof(buffer), &actual, &flags) != 1 ||
        flags != expected_flags) {
        fail("present ATTR_CMN_FLAGS must be decoded");
    }
    puts("PASS returned ATTR_CMN_FLAGS is decoded");

    returned.commonattr = 0;
    memcpy(buffer + sizeof(length), &returned, sizeof(returned));
    flags = 0xdeadbeefu;
    if (read_returned_flags(buffer, sizeof(buffer), &actual, &flags) != 0 ||
        flags != 0xdeadbeefu) {
        fail("omitted ATTR_CMN_FLAGS must not overwrite output");
    }
    puts("PASS omitted ATTR_CMN_FLAGS is not decoded");

    returned.commonattr = ATTR_CMN_FLAGS;
    memcpy(buffer + sizeof(length), &returned, sizeof(returned));
    length = (uint32_t)(header + sizeof(uint16_t));
    memcpy(buffer, &length, sizeof(length));
    if (read_returned_flags(buffer, sizeof(buffer), &actual, &flags) != -1) {
        fail("truncated ATTR_CMN_FLAGS must be rejected");
    }
    puts("PASS truncated ATTR_CMN_FLAGS is rejected");

    length = (uint32_t)(header - 1u);
    memcpy(buffer, &length, sizeof(length));
    if (read_returned_flags(buffer, sizeof(buffer), &actual, &flags) != -1) {
        fail("truncated returned-attribute header must be rejected");
    }
    puts("PASS truncated returned-attribute header is rejected");
}

static void test_descriptor_probe_continuation(void) {
    if (should_probe_descriptor_after_path_result(0, 1) != 1) {
        fail("descriptor query must continue when path flags are returned");
    }
    if (should_probe_descriptor_after_path_result(0, 0) != 1) {
        fail("descriptor query must continue when path flags are omitted");
    }
    if (should_probe_descriptor_after_path_result(-1, -1) != 1) {
        fail("descriptor query must continue after path syscall error");
    }
    if (should_probe_descriptor_after_path_result(0, -1) != 0) {
        fail("malformed successful path response must stop this sample");
    }
    puts("PASS descriptor query continuation policy");
}

static int fake_fgetattrlist(int fd, struct attrlist *attrs, void *buffer,
                              size_t capacity, unsigned long options) {
    (void)fd;
    (void)attrs;
    (void)options;
    static int calls = 0;
    calls++;
    if (capacity < sizeof(uint32_t) + sizeof(attribute_set_t) + sizeof(uint32_t)) {
        return -1;
    }
    uint32_t length = (uint32_t)(sizeof(uint32_t) + sizeof(attribute_set_t) + sizeof(uint32_t));
    attribute_set_t returned = {0};
    returned.commonattr = ATTR_CMN_FLAGS;
    uint32_t flags = 0x00100000u;
    memcpy(buffer, &length, sizeof(length));
    memcpy((unsigned char *)buffer + sizeof(length), &returned, sizeof(returned));
    memcpy((unsigned char *)buffer + sizeof(length) + sizeof(returned), &flags, sizeof(flags));
    return calls > 0 ? 0 : -1;
}

static int fake_fgetattrlist_calls = 0;
static int counted_fake_fgetattrlist(int fd, struct attrlist *attrs, void *buffer,
                                     size_t capacity, unsigned long options) {
    fake_fgetattrlist_calls++;
    (void)fd;
    (void)attrs;
    (void)options;
    if (capacity < sizeof(uint32_t) + sizeof(attribute_set_t) + sizeof(uint32_t)) {
        return -1;
    }
    uint32_t length = (uint32_t)(sizeof(uint32_t) + sizeof(attribute_set_t) + sizeof(uint32_t));
    attribute_set_t returned = {0};
    returned.commonattr = ATTR_CMN_FLAGS;
    uint32_t flags = 0x00100000u;
    memcpy(buffer, &length, sizeof(length));
    memcpy((unsigned char *)buffer + sizeof(length), &returned, sizeof(returned));
    memcpy((unsigned char *)buffer + sizeof(length) + sizeof(returned), &flags, sizeof(flags));
    return 0;
}

static void test_descriptor_query_invocation(void) {
    int rootfd = open(".", O_RDONLY | O_DIRECTORY | O_CLOEXEC);
    if (rootfd < 0) fail("open current directory for descriptor-query test");

    descriptor_query_context_t context = {
        .rootfd = rootfd,
        .path = ".",
        .fgetattrlist_call = counted_fake_fgetattrlist
    };

    fake_fgetattrlist_calls = 0;
    if (run_descriptor_query_after_path_result(-1, -1,
                                               perform_descriptor_query, &context) != 1 ||
        fake_fgetattrlist_calls != 1) {
        close(rootfd);
        fail("path syscall error must invoke descriptor fgetattrlist query");
    }

    fake_fgetattrlist_calls = 0;
    if (run_descriptor_query_after_path_result(0, 0,
                                               perform_descriptor_query, &context) != 1 ||
        fake_fgetattrlist_calls != 1) {
        close(rootfd);
        fail("omitted path flags must invoke descriptor fgetattrlist query");
    }

    fake_fgetattrlist_calls = 0;
    if (run_descriptor_query_after_path_result(0, -1,
                                               perform_descriptor_query, &context) != 0 ||
        fake_fgetattrlist_calls != 0) {
        close(rootfd);
        fail("malformed successful path response must not invoke descriptor query");
    }

    close(rootfd);
    puts("PASS descriptor fgetattrlist invocation after path error/omission");
}

static void test_bulk_record_boundaries(void) {
    if (!bulk_record_boundary_valid(0, 60, 1)) {
        fail("an unpadded final record may end at its payload boundary");
    }
    if (bulk_record_boundary_valid(0, 60, 0)) {
        fail("an unpadded non-final record must be rejected");
    }
    if (!bulk_record_boundary_valid(64, 64, 0)) {
        fail("an aligned non-final record must preserve the next start");
    }
    if (bulk_record_boundary_valid(4, 64, 1)) {
        fail("an unaligned record start must be rejected");
    }
    puts("PASS 8-byte bulk record framing");
}

int main(void) {
    test_descriptor_query_invocation();
    test_bulk_record_boundaries();
    test_returned_flags();
    test_descriptor_probe_continuation();
    puts("All returned-attribute diagnostic tests passed.");
    return 0;
}
