package ro.oxihybrid.core.hook;

import ro.oxihybrid.core.NativeLibrary;

import java.lang.reflect.Field;
import java.util.ArrayList;
import java.util.List;

/**
 * rs-238: the multiversion kernel's REAL call-site -- the handshake packet,
 * the only place the client's protocol number actually crosses the JVM.
 *
 * <p><b>The path.</b> The agent (rs-238 {@code HandshakeGate}) injects one
 * call at the head of {@code ServerHandshakeNetHandler}'s single handler
 * method, matched by DESCRIPTOR
 * {@code (Lnet/minecraft/network/play/client/CHandshakePacket;)V} so the
 * SRG-renamed method name never matters. This hook then reads the protocol
 * number off the live packet and feeds it to {@code multiversion}
 * ({@code mvMapProtocol}) -- the kernel maps the real protocol the real
 * client announced, instead of the synthetic 754/578/1 the boot exerciser
 * feeds it.
 *
 * <p><b>SRG-proof by the same rule as the rest of the family.</b> Fields are
 * never looked up by name: the packet's two {@code int} fields (protocol,
 * port) are found by type, disambiguated by value range -- a protocol number
 * is 107..1200 in 2026, this server's port is 25575 -- and the enum state
 * field confirms the packet shape. When the two ints are both plausible
 * protocols or neither is, the hook refuses and counts, rather than feed the
 * kernel a guess. A wrong number mapped would poison the kernel's table; a
 * refusal costs one counter.
 *
 * <p><b>Fail-open, counted, silent.</b> Every outcome is a counter: calls,
 * mapped, refused. Nothing throws, nothing changes the handshake, vanilla
 * continues untouched. Kill switch is the shared {@code OXIHYBRID_READBACK=0}
 * family behavior.
 */
public final class HandshakeHook {
    private HandshakeHook() {
    }

    /** Any protocol number in 2026 for versions 1.9..1.21+ lives here. */
    static final int PROTOCOL_MIN = 107;
    static final int PROTOCOL_MAX = 1200;

    private static volatile long calls;
    private static volatile long mapped;
    private static volatile long refused;
    /** The last protocol a real client announced; -1 until one maps. */
    private static volatile int lastProtocol = -1;

    /**
     * Called from the injected gate at the head of the handshake handler.
     * Takes {@code Object}: the mod never needs the Minecraft class on any
     * compile classpath, and reflection by type does the rest.
     */
    public static void onHandshake(Object packet) {
        if (packet == null) {
            return;
        }
        calls++;
        try {
            if (!NativeLibrary.isLoaded()) {
                refused++;
                return;
            }
            Class<?> c = packet.getClass();
            // Guard on the official class simple name: classes are NOT SRG in
            // 1.16.5, so this string is stable on Forge/Mohist.
            if (!"CHandshakePacket".equals(c.getSimpleName())) {
                refused++;
                return;
            }
            Field enumField = null;
            List<Field> ints = new ArrayList<>(2);
            for (Field f : c.getDeclaredFields()) {
                if (f.getType().isEnum()) {
                    if (enumField == null) {
                        enumField = f;
                    }
                } else if (f.getType() == int.class && ints.size() < 2) {
                    ints.add(f);
                }
            }
            if (enumField == null || ints.size() != 2) {
                refused++;
                return;
            }
            ints.get(0).setAccessible(true);
            ints.get(1).setAccessible(true);
            int a = ints.get(0).getInt(packet);
            int b = ints.get(1).getInt(packet);
            int protocol = pickProtocol(a, b);
            if (protocol <= 0) {
                refused++;
                return;
            }
            int rc = NativeLibrary.mvMapProtocol(protocol);
            if (rc >= 0) {
                mapped++;
                lastProtocol = protocol;
            } else {
                refused++;
            }
        } catch (Throwable t) {
            refused++;
        }
    }

    /**
     * Which of the two ints is the protocol. Unambiguous only when exactly
     * one of them is in the plausible protocol range; anything else refuses
     * (returns {@code -1}) instead of guessing.
     */
    static int pickProtocol(int a, int b) {
        boolean aP = a >= PROTOCOL_MIN && a <= PROTOCOL_MAX;
        boolean bP = b >= PROTOCOL_MIN && b <= PROTOCOL_MAX;
        if (aP && !bP) {
            return a;
        }
        if (bP && !aP) {
            return b;
        }
        return -1;
    }

    /** The protocol number of the last handshake that mapped; -1 = none yet. */
    public static int lastProtocol() {
        return lastProtocol;
    }

    public static long calls() {
        return calls;
    }

    public static long mapped() {
        return mapped;
    }

    public static long refused() {
        return refused;
    }

    /** Compact note for the boot receipt. */
    public static String summary() {
        return "handshake: calls=" + calls + " mapped=" + mapped + " refused=" + refused;
    }
}
