package ro.oxihybrid.core.hook;

import org.junit.jupiter.api.Test;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertTrue;

/**
 * The handshake hook's protocol pick, proven without a server and without a
 * native library. Two shapes matter:
 *
 * <ul>
 *   <li>exactly one int in the plausible protocol range -> that one wins;</li>
 *   <li>ambiguous or no candidate -> refuse (-1), never guess.</li>
 * </ul>
 *
 * <p>The field discovery itself (by type, never by name) is exercised too:
 * the fake packet classes below carry the same field TYPES as
 * {@code CHandshakePacket} (two ints, one enum, one String), in both
 * declaration orders.
 */
class HandshakeHookTest {

    enum State {
        STATUS, LOGIN
    }

    /** Field order as 1.16.5 declares it: protocol, ip, port, nextState. */
    static class FakeHandshakeA {
        public int protocolVersion;
        public String ip;
        public int port;
        public State nextState;
        FakeHandshakeA(int protocol, int port) {
            this.protocolVersion = protocol;
            this.port = port;
        }
    }

    /** Mirror order, to prove the pick does not depend on declaration order. */
    static class FakeHandshakeB {
        public State nextState;
        public int port;
        public int protocolVersion;
        public String ip;
        FakeHandshakeB(int protocol, int port) {
            this.port = port;
            this.protocolVersion = protocol;
        }
    }

    @Test
    void picksProtocolAgainstTheServerPort() {
        // This server: 25575 (gate backend port) is NOT in [107, 1200].
        assertEquals(754, HandshakeHook.pickProtocol(754, 25575));
        assertEquals(754, HandshakeHook.pickProtocol(25575, 754));
        assertEquals(578, HandshakeHook.pickProtocol(578, 25565));
    }

    @Test
    void refusesAmbiguityInsteadOfGuessing() {
        // both plausible: a proxy on port 700 talking protocol 754
        assertEquals(-1, HandshakeHook.pickProtocol(754, 700));
        // neither plausible: junk fields
        assertEquals(-1, HandshakeHook.pickProtocol(-1, 0));
        assertEquals(-1, HandshakeHook.pickProtocol(99999, 3));
    }

    @Test
    void rangeBoundsMatchTheEra() {
        assertEquals(-1, HandshakeHook.pickProtocol(106, 25575)); // below 1.9
        assertEquals(-1, HandshakeHook.pickProtocol(1201, 25575)); // future junk
        assertEquals(107, HandshakeHook.pickProtocol(107, 25575));
        assertEquals(1200, HandshakeHook.pickProtocol(1200, 25575));
    }

    @Test
    void onHandshakeCountsAndRefusesWithoutNative() {
        long beforeCalls = HandshakeHook.calls();
        long beforeRefused = HandshakeHook.refused();
        // No native library in the test JVM: isLoaded() is false, so every
        // call must be counted and refused, and nothing may throw.
        HandshakeHook.onHandshake(new FakeHandshakeA(754, 25575));
        HandshakeHook.onHandshake(new FakeHandshakeB(754, 25575));
        HandshakeHook.onHandshake(null);
        HandshakeHook.onHandshake("not a packet at all");
        assertEquals(beforeCalls + 3, HandshakeHook.calls());
        assertTrue(HandshakeHook.refused() >= beforeRefused + 2,
                "fara nativ, pachetele reale trebuie numarate ca refuzate");
        // The summary stays a single line and carries the counters.
        String s = HandshakeHook.summary();
        assertTrue(s.contains("handshake:") && s.contains("refused="));
    }

    @Test
    void wrongShapeIsRefusedBeforeAnyKernelCall() {
        // Two int fields but NO enum state field -> not a handshake packet.
        class NotHandshake {
            public int a;
            public int b;
        }
        long before = HandshakeHook.refused();
        HandshakeHook.onHandshake(new NotHandshake());
        assertEquals(before + 1, HandshakeHook.refused());
    }
}
