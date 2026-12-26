package ro.oxihybrid.core.hook;

import ro.oxihybrid.core.NativeLibrary;

/**
 * Off-heap chunk-section storage -- the Java face of the Rust section-arena
 * kernel. The plan comes from ForgeRust's {@code SectionArena}/{@code
 * ChunkCompact}/{@code trim_process_memory}, taken as an idea and
 * reimplemented: chunk-section bytes live in malloc'd memory the GC never
 * scans, and Java holds only stable integer handles.
 *
 * <p><b>Contract.</b> Every method is fail-closed: any throw, null or negative
 * answer from the native side is counted in {@link #refused} and returned as a
 * negative number. Nothing here can break a tick -- a caller that gets a
 * negative simply keeps its own Java-side storage, which is the vanilla
 * behaviour anyway.
 *
 * <p><b>Why a hook and not a call site.</b> Nothing in this class imports
 * {@code net.minecraft.*}: the build has no Minecraft classpath, so a hook
 * stays compilable and the ASM agent wires the call site at runtime.
 */
public final class SectionArenaHook {
    private SectionArenaHook() { }

    public static final int OP_CREATE = 0;
    public static final int OP_PUT = 1;
    public static final int OP_GET = 2;
    public static final int OP_RELEASE = 3;
    public static final int OP_COMPACT = 4;
    public static final int OP_MAYBE_COMPACT = 5;
    public static final int OP_TRIM = 6;
    public static final int OP_STATS = 7;
    public static final int OP_DESTROY = 8;

    // Counters: a fallback that is never counted is a fallback nobody notices.
    public static volatile long creates;
    public static volatile long puts;
    public static volatile long gets;
    public static volatile long releases;
    public static volatile long compactions;
    public static volatile long trims;
    public static volatile long destroys;
    public static volatile long refused;

    /** Creates an arena of at least {@code capacityBytes}; id &gt; 0, or negative. */
    public static long create(int capacityBytes) {
        try {
            if (capacityBytes <= 0) {
                refused++;
                return -2;
            }
            long id = NativeLibrary.sectionArena(OP_CREATE, capacityBytes, null, null);
            if (id > 0) {
                creates++;
            } else {
                refused++;
            }
            return id;
        } catch (Throwable t) {
            refused++;
            return -1;
        }
    }

    /** Stores one section; returns its handle (&gt;= 0) or negative on refusal. */
    public static long put(long id, byte[] section) {
        try {
            if (id <= 0 || section == null || section.length == 0) {
                refused++;
                return -2;
            }
            long h = NativeLibrary.sectionArena(OP_PUT, pack(id, 0L), section, null);
            if (h >= 0) {
                puts++;
            } else {
                refused++;
            }
            return h;
        } catch (Throwable t) {
            refused++;
            return -1;
        }
    }

    /** Reads a section into {@code into}; returns the byte count, or negative. */
    public static int get(long id, long handle, byte[] into) {
        try {
            if (id <= 0 || handle < 0 || into == null || into.length == 0) {
                refused++;
                return -2;
            }
            int n = (int) NativeLibrary.sectionArena(OP_GET, pack(id, handle), into, null);
            if (n >= 0) {
                gets++;
            } else {
                refused++;
            }
            return n;
        } catch (Throwable t) {
            refused++;
            return -1;
        }
    }

    /** Marks a section dead; the bytes go away at the next compact. */
    public static boolean release(long id, long handle) {
        try {
            if (id <= 0 || handle < 0) {
                refused++;
                return false;
            }
            long rc = NativeLibrary.sectionArena(OP_RELEASE, pack(id, handle), null, null);
            if (rc == 0) {
                releases++;
                return true;
            }
            refused++;
            return false;
        } catch (Throwable t) {
            refused++;
            return false;
        }
    }

    /** Slides live bytes to the front; returns how many moved, or negative. */
    public static int compact(long id) {
        try {
            if (id <= 0) {
                refused++;
                return -2;
            }
            int moved = (int) NativeLibrary.sectionArena(OP_COMPACT, id, null, null);
            if (moved >= 0) {
                compactions++;
            } else {
                refused++;
            }
            return moved;
        } catch (Throwable t) {
            refused++;
            return -1;
        }
    }

    /** Compacts only when the waste justifies the pass; returns moved count. */
    public static int maybeCompact(long id) {
        try {
            if (id <= 0) {
                refused++;
                return -2;
            }
            int moved = (int) NativeLibrary.sectionArena(OP_MAYBE_COMPACT, id, null, null);
            if (moved >= 0) {
                compactions++;
            } else {
                refused++;
            }
            return moved;
        } catch (Throwable t) {
            refused++;
            return -1;
        }
    }

    /** Gives the unused tail back to the OS; returns the new capacity. */
    public static int trim(long id) {
        try {
            if (id <= 0) {
                refused++;
                return -2;
            }
            int cap = (int) NativeLibrary.sectionArena(OP_TRIM, id, null, null);
            if (cap >= 0) {
                trims++;
            } else {
                refused++;
            }
            return cap;
        } catch (Throwable t) {
            refused++;
            return -1;
        }
    }

    /**
     * Eight counters: capacity, used, live, dead, live slots, free handles,
     * compactions, slot-table length. {@code null} when the arena is gone.
     */
    public static int[] stats(long id) {
        try {
            if (id <= 0) {
                refused++;
                return null;
            }
            int[] out = new int[8];
            long rc = NativeLibrary.sectionArena(OP_STATS, id, null, out);
            if (rc == 0) {
                return out;
            }
            refused++;
            return null;
        } catch (Throwable t) {
            refused++;
            return null;
        }
    }

    /** Frees the whole block; the arena id is dead afterwards. */
    public static boolean destroy(long id) {
        try {
            if (id <= 0) {
                refused++;
                return false;
            }
            long rc = NativeLibrary.sectionArena(OP_DESTROY, id, null, null);
            if (rc == 0) {
                destroys++;
                return true;
            }
            refused++;
            return false;
        } catch (Throwable t) {
            refused++;
            return false;
        }
    }

    /** One line for the log: counters plus the eight arena numbers. */
    public static String statsLine(long id) {
        int[] s = stats(id);
        if (s == null) {
            return "section_arena id=" + id + " gone; refused=" + refused;
        }
        return "section_arena id=" + id + " cap=" + s[0] + " used=" + s[1]
                + " live=" + s[2] + " dead=" + s[3] + " slots=" + s[4]
                + " free=" + s[5] + " compactions=" + s[6]
                + " | calls: create=" + creates + " put=" + puts + " get=" + gets
                + " rel=" + releases + " refused=" + refused;
    }

    private static long pack(long id, long handle) {
        return (id << 32) | (handle & 0xFFFFFFFFL);
    }
}
