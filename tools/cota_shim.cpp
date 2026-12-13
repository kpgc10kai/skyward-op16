// Keep the non-payload OPPO module partitions in the target metadata,
// while letting update_engine delete its own cow group and cow partitions.
// update_engine_sideload links liblp.so dynamically, so these definitions
// take precedence over liblp's when preloaded. The symbols use the platform
// libc++ ABI (std::__1), not the NDK's std::__ndk1.

#include <cstddef>
#include <cstring>
#include <dlfcn.h>
#include <fcntl.h>
#include <unistd.h>

__attribute__((constructor)) static void loaded() {
    int fd = open("/data/local/tmp/cota_shim.loaded", O_WRONLY | O_CREAT | O_TRUNC, 0644);
    if (fd >= 0) {
        write(fd, "1", 1);
        close(fd);
    }
}

namespace {

using Method = bool (*)(void*, const char*, std::size_t);

Method original(const char* name) {
    return reinterpret_cast<Method>(dlsym(RTLD_NEXT, name));
}

bool is_module(const char* name, std::size_t size) {
    static constexpr char company[] = "my_company";
    static constexpr char preload[] = "my_preload";
    if (size < sizeof(company) - 1) {
        return false;
    }
    return std::memcmp(name, company, sizeof(company) - 1) == 0
        || std::memcmp(name, preload, sizeof(preload) - 1) == 0;
}

bool is_cow(const char* name, std::size_t size) {
    return size == 3 && std::memcmp(name, "cow", 3) == 0;
}

}  // namespace

extern "C" {

bool keep_partition(void*, const char*, std::size_t)
    asm("_ZN7android6fs_mgr15MetadataBuilder15RemovePartitionENSt3__117basic_string_viewIcNS2_11char_traitsIcEEEE");

bool keep_group(void*, const char*, std::size_t)
    asm("_ZN7android6fs_mgr15MetadataBuilder24RemoveGroupAndPartitionsENSt3__117basic_string_viewIcNS2_11char_traitsIcEEEE");

bool keep_partition(void* self, const char* name, std::size_t size) {
    if (is_module(name, size)) {
        return true;
    }
    Method fn = original("_ZN7android6fs_mgr15MetadataBuilder15RemovePartitionENSt3__117basic_string_viewIcNS2_11char_traitsIcEEEE");
    return fn ? fn(self, name, size) : false;
}

bool keep_group(void* self, const char* name, std::size_t size) {
    if (!is_cow(name, size)) {
        return true;
    }
    Method fn = original("_ZN7android6fs_mgr15MetadataBuilder24RemoveGroupAndPartitionsENSt3__117basic_string_viewIcNS2_11char_traitsIcEEEE");
    return fn ? fn(self, name, size) : false;
}

}
