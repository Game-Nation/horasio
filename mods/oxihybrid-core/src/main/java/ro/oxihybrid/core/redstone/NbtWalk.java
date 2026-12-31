package ro.oxihybrid.core.redstone;

import java.lang.reflect.Field;
import java.util.List;
import java.util.Map;

/**
 * Reflection-by-type NBT walker -- the same discipline as
 * {@code SectionShadow}, extended to the saved chunk's tag graph.
 *
 * <p><b>The rule that makes it SRG-proof.</b> Minecraft's FIELD and METHOD
 * names are obfuscated on the runtime ({@code field_1234_a}); its CLASS names
 * and its DATA (registry names, NBT keys) are not. So this walker never asks
 * for a field by name: it reads an object's declared fields, matches them by
 * TYPE ({@code Map}, {@code String}, {@code byte}, {@code long[]},
 * {@code List}), and reads the value. On a CompoundNBT it finds the string
 * map; on a StringTag it finds the one String field; on a LongArrayTag it
 * finds the {@code long[]}. The graph shape and the NBT keys ("Level",
 * "Sections", "Palette", "BlockStates", "Name", "Properties", "lit") are
 * data, identical on Mohist, Forge, and the vanilla mappings.
 *
 * <p><b>Why it must be reflection at all.</b> The walker lives in the mod's
 * compile classpath WITHOUT Minecraft (the CI javac job excludes Forge
 * classes), so it cannot name {@code CompoundNBT} directly. Every input is
 * {@code Object}; every read is by type. The unit tests prove the same logic
 * on plain fake tag objects, which is exactly what the reflection sees.
 *
 * <p>Every helper returns a sentinel (null / -1) on absence instead of
 * throwing; the caller counts and moves on.
 */
final class NbtWalk {
    private NbtWalk() {
    }

    /**
     * The string map of a compound tag: the first declared field whose type
     * is {@code Map}. CompoundNBT owns exactly one; fake tags in tests do
     * too. Returns null when there is no Map field.
     */
    @SuppressWarnings("unchecked")
    static Map<String, Object> compoundOf(Object tag) {
        if (tag == null) {
            return null;
        }
        for (Class<?> c = tag.getClass(); c != null && c != Object.class; c = c.getSuperclass()) {
            for (Field f : c.getDeclaredFields()) {
                if (f.getType() == Map.class) {
                    try {
                        f.setAccessible(true);
                        Object v = f.get(tag);
                        if (v instanceof Map) {
                            return (Map<String, Object>) v;
                        }
                        return null;
                    } catch (Throwable t) {
                        return null;
                    }
                }
            }
        }
        return null;
    }

    /** The value of the first {@code String} field, or null. */
    static String stringOf(Object tag) {
        if (tag == null) {
            return null;
        }
        for (Class<?> c = tag.getClass(); c != null && c != Object.class; c = c.getSuperclass()) {
            for (Field f : c.getDeclaredFields()) {
                if (f.getType() == String.class) {
                    try {
                        f.setAccessible(true);
                        return (String) f.get(tag);
                    } catch (Throwable t) {
                        return null;
                    }
                }
            }
        }
        return null;
    }

    /** The value of the first {@code byte} field, or {@code -1}. */
    static byte byteOf(Object tag) {
        if (tag == null) {
            return -1;
        }
        for (Class<?> c = tag.getClass(); c != null && c != Object.class; c = c.getSuperclass()) {
            for (Field f : c.getDeclaredFields()) {
                if (f.getType() == byte.class) {
                    try {
                        f.setAccessible(true);
                        return f.getByte(tag);
                    } catch (Throwable t) {
                        return -1;
                    }
                }
            }
        }
        return -1;
    }

    /** The value of the first {@code int} field, or {@code Integer.MIN_VALUE}. */
    static int intOf(Object tag) {
        if (tag == null) {
            return Integer.MIN_VALUE;
        }
        for (Class<?> c = tag.getClass(); c != null && c != Object.class; c = c.getSuperclass()) {
            for (Field f : c.getDeclaredFields()) {
                if (f.getType() == int.class) {
                    try {
                        f.setAccessible(true);
                        return f.getInt(tag);
                    } catch (Throwable t) {
                        return Integer.MIN_VALUE;
                    }
                }
            }
        }
        return Integer.MIN_VALUE;
    }

    /** The value of the first {@code long[]} field, or null. */
    static long[] longsOf(Object tag) {
        if (tag == null) {
            return null;
        }
        for (Class<?> c = tag.getClass(); c != null && c != Object.class; c = c.getSuperclass()) {
            for (Field f : c.getDeclaredFields()) {
                if (f.getType() == long[].class) {
                    try {
                        f.setAccessible(true);
                        return (long[]) f.get(tag);
                    } catch (Throwable t) {
                        return null;
                    }
                }
            }
        }
        return null;
    }

    /** The value of the first {@code List} field, or null. */
    @SuppressWarnings("unchecked")
    static List<Object> listOf(Object tag) {
        if (tag == null) {
            return null;
        }
        for (Class<?> c = tag.getClass(); c != null && c != Object.class; c = c.getSuperclass()) {
            for (Field f : c.getDeclaredFields()) {
                if (f.getType() == List.class) {
                    try {
                        f.setAccessible(true);
                        Object v = f.get(tag);
                        if (v instanceof List) {
                            return (List<Object>) v;
                        }
                        return null;
                    } catch (Throwable t) {
                        return null;
                    }
                }
            }
        }
        return null;
    }
}
