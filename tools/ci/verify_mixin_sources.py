#!/usr/bin/env python3
"""The mixin source parses and names the types Minecraft actually has.

WHY THIS EXISTS, AND WHAT IT DOES NOT PROVE
-------------------------------------------
The first real consumer of a kernel is a Mixin on `VoxelShapes`, and no Forge
toolchain exists in this environment. A file that has never been compiled is a
file that is probably wrong in a way that costs a boot cycle to find: a wrong
parameter type, a method name that does not exist in 1.16.5, an annotation that
does not apply to a static method.

So this compiles it against stubs that mirror the real 1.16.5 signatures, taken
from the MCP names the rest of the project already uses. What that proves:

  * the file is syntactically valid Java 8;
  * every Minecraft type it mentions resolves, and with the shape it uses;
  * every annotation it uses accepts the element it is on;
  * the injection method signature is the one the target method has.

What it does NOT prove: that the MCP name `func_241457_a_` is the right method
IN THIS MINECRAFT BUILD, or that the mixin applies at runtime. Stubs are written
by hand from the names the project already trusts, so a stub can be wrong the
same way the source is wrong. The first boot is the test for that, and
`EntityBoxHook.summary()` is how the boot tells you the answer.

The distinction matters here more than usual: this repo spent a week with five
native methods that could not be called while the log said the native path was
active. A checker that prints PASS for a file it merely parsed would repeat that
mistake with a different noun. Hence the explicit list above of what is proven.

  tools/ci/verify_mixin_sources.py            # compile against stubs, report
  tools/ci/verify_mixin_sources.py --keep     # leave the build dir for reading
"""
from __future__ import annotations

import json
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parents[2]
MIXIN_DIR = ROOT / "mods/oxihybrid-core/src/main/java/ro/oxihybrid/core/mixin"
HOOK_DIR = ROOT / "mods/oxihybrid-core/src/main/java/ro/oxihybrid/core/hook"
# The mixin calls into core/net (PacketCompressHook, DeflaterInput) and into
# core (NativeLibrary). build_mod.sh compiles those in its FIRST javac pass and
# puts them on the second one's classpath, which is why this checker has to do
# the same: a compile check that omits a file the real build includes is a
# check of a different program.
NET_DIR = ROOT / "mods/oxihybrid-core/src/main/java/ro/oxihybrid/core/net"
CONFIG = ROOT / "mods/oxihybrid-core/src/main/resources/oxihybrid-core.mixins.json"
MODS_TOML = ROOT / "mods/oxihybrid-core/src/main/resources/META-INF/mods.toml"

# The stubs. Every type the mixin mentions, with the members it uses and no
# more: a stub with extra members would hide a wrong call, a stub with fewer
# would reject a correct one.
STUBS = {
    # The two types ChunkListReuseMixin names. Found by
    # check_every_import_has_a_stub() BEFORE a build failed on them, which is
    # the whole point of adding that check after being surprised twice.
    "net/minecraft/world/server/ChunkHolder.java": """
package net.minecraft.world.server;

/** Stub: the mixin only puts these in a list. */
public class ChunkHolder {
}
""",
    "net/minecraft/world/server/ServerChunkProvider.java": """
package net.minecraft.world.server;

/** Stub: the mixin targets tickChunks on it. */
public class ServerChunkProvider {
}
""",

    # GUAVA, SAME STORY AS FASTUTIL: it ships with Minecraft, and the same
    # build failed on it next. Only the two static methods the mixin calls.
    "com/google/common/collect/Lists.java": """
package com.google.common.collect;
import java.util.ArrayList;
import java.util.List;
/** Stub: only newArrayList(Iterable), which the mixin redirects. */
public final class Lists {
    private Lists() { }
    public static <E> ArrayList<E> newArrayList(Iterable<? extends E> e) {
        return new ArrayList<E>();
    }
}
""",
    "com/google/common/collect/Iterators.java": """
package com.google.common.collect;
import java.util.Collection;
import java.util.Iterator;
/** Stub: only addAll, which the redirect calls instead of allocating. */
public final class Iterators {
    private Iterators() { }
    public static <T> boolean addAll(Collection<T> addTo, Iterator<? extends T> i) {
        boolean changed = false;
        while (i.hasNext()) { changed |= addTo.add(i.next()); }
        return changed;
    }
}
""",

    # The two net.minecraft types PlayerTrackingSetMixin needs, in the same
    # minimal shape as the stubs above: enough to compile, no behaviour.
    #
    # `ServerPlayerEntity` extends Entity because the mixin declares
    # `Set<ServerPlayerEntity>` and the field it shadows is declared the same
    # way upstream; a bare class would compile too, but a wrong hierarchy is the
    # kind of thing a stub should not invent.
    #
    # `ChunkManager.EntityTracker` is a static nested class -- the mixin targets
    # `ChunkManager.EntityTracker.class`, so the stub must nest it, or the
    # @Mixin target does not resolve and the failure looks like a missing import.
    "net/minecraft/entity/player/ServerPlayerEntity.java": """
package net.minecraft.entity.player;

import net.minecraft.entity.Entity;

public class ServerPlayerEntity extends Entity {
}
""",
    "net/minecraft/world/server/ChunkManager.java": """
package net.minecraft.world.server;

import net.minecraft.entity.Entity;

public class ChunkManager {
    public static class EntityTracker {
        public EntityTracker(ChunkManager parent, Entity entity, int maxDistance,
                             int tickInterval, boolean alwaysUpdateVelocity) { }
    }
}
""",

    # FASTUTIL IS NOT A MISSING DEPENDENCY -- IT SHIPS WITH MINECRAFT.
    # ------------------------------------------------------------
    # PlayerTrackingSetMixin swaps ChunkManager.EntityTracker's HashSet for an
    # ObjectOpenHashSet, which is exactly the substitution Lithium makes. The
    # type is on every 1.16.5 classpath. What it was NOT on is this file's stub
    # list -- so `build_mod.sh` (which compiles the mixins against these stubs,
    # because there is no Forge toolchain here) failed with
    #
    #   error: package it.unimi.dsi.fastutil.objects does not exist
    #
    # and the jar never got built. build.yml does not run build_mod.sh at all,
    # so a green build said nothing about it. Found on the owner's runner, in
    # bench/live/BUILD-FAILED.md, which is why that file exists now.
    "it/unimi/dsi/fastutil/objects/ObjectOpenHashSet.java": """
package it.unimi.dsi.fastutil.objects;
import java.util.Collection;
import java.util.Set;
/** Stub: only the constructor the mixin calls. */
public class ObjectOpenHashSet<K> implements Set<K> {
    public ObjectOpenHashSet() { }
    public ObjectOpenHashSet(Collection<? extends K> c) { }
    public int size() { return 0; }
    public boolean isEmpty() { return true; }
    public boolean add(K k) { return true; }
    public boolean remove(Object o) { return false; }
    public boolean contains(Object o) { return false; }
    public java.util.Iterator<K> iterator() { return null; }
    public Object[] toArray() { return null; }
    public <T> T[] toArray(T[] a) { return a; }
    public boolean containsAll(Collection<?> c) { return false; }
    public boolean addAll(Collection<? extends K> c) { return false; }
    public boolean retainAll(Collection<?> c) { return false; }
    public boolean removeAll(Collection<?> c) { return false; }
    public void clear() { }
}
""",

    # Added when NetworkCompressMixin was written. Without it javac has no type
    # for the @Mixin target and the build fails with "cannot find symbol:
    # class NetworkManager" -- which is exactly how the level-1 deflater first
    # shipped: red build step, no server boot, no measurement, one more hour
    # spent on an import instead of on performance.
    #
    # The stub carries only what the mixin touches: the class name for @Mixin
    # and nothing else, because the constructor redirect is matched by the
    # string "java/util/zip/Deflater", not by a method on this type.
    "net/minecraft/network/NetworkManager.java": """
package net.minecraft.network;

public class NetworkManager {
}
""",
    # THE SWEEP ITSELF, NOT THE CLASS THAT SOUNDS LIKE IT.
    # -------------------------------------------------
    # This stub used to declare `VoxelShapes.func_241457_a_(IBlockReader,
    # Entity, AxisAlignedBB, ISelectionContext)`. That method does not exist.
    # The stub was the only reason it compiled, and it is why the mixin failed
    # at runtime with "could not find any targets matching", twice:
    #
    #   run 48949802282: ... 'func_241457_a_' in VoxelShapes. No refMap loaded.
    #   run 48950214284: ... 'func_241457_a_' in VoxelShapes. Using refmap
    #                    oxihybrid-core.refmap.json
    #
    # The refmap being loaded changed nothing, because the name was wrong and
    # the signature was wrong. `func_241457_a_` is
    # ICollisionReader.b(Entity, ISelectionContext, BiPredicate)Stream
    # (mappings 33105). VoxelShapes has no such member at all.
    #
    # The member the profile actually ranks is
    # VoxelShapeSpliterator.func_234878_a_(Consumer)Z (mappings 33129) -- the
    # tryAdvance of the iterator that walks the shape. So the stub is that
    # class, with that method, and a signature a real implementation could
    # have. A stub that mirrors a method nobody wrote is a compile that proves
    # nothing.
    # NO NETTY IN THIS STUB, AND THAT IS THE POINT.
    # -------------------------------------------
    # The first version declared `extends ChannelOutboundHandlerAdapter` and
    # took `ByteBuf`/`ChannelHandlerContext` parameters, and javac failed on it
    # in the build:
    #
    #   NettyCompressionEncoder.java:4: error: package io.netty.buffer does not exist
    #
    # Netty is not on this compile's classpath and does not need to be. The
    # mixins here redirect `new Deflater(...)` and `Deflater.setInput(...)`:
    # both are java.util.zip, both are in the JDK, and neither needs the
    # Netty types to type-check. A stub that carries a dependency the real
    # compile does not have is a stub that breaks the build it was meant to
    # make possible.
    "net/minecraft/network/NettyCompressionEncoder.java": """
package net.minecraft.network;

import java.util.zip.Deflater;

public class NettyCompressionEncoder {
    private final Deflater deflater;
    public NettyCompressionEncoder(int threshold) {
        this.deflater = new Deflater();
    }
    public void setThreshold(int threshold) {
    }
    public void encode(Object ctx, Object in, Object out) {
    }
}
""",
    "net/minecraft/util/math/shapes/VoxelShapeSpliterator.java": """
package net.minecraft.util.math.shapes;

import java.util.function.Consumer;

public class VoxelShapeSpliterator implements java.util.Iterator<VoxelShape> {
    public boolean tryAdvance(Consumer<? super VoxelShape> action) {
        return false;
    }
    @Override public boolean hasNext() { return false; }
    @Override public VoxelShape next() { return null; }
}
""",
    "net/minecraft/util/math/shapes/VoxelShapes.java": """
package net.minecraft.util.math.shapes;

public final class VoxelShapes {
    public static VoxelShape empty() { return null; }
}
""",
    "net/minecraft/util/math/shapes/VoxelShape.java": """
package net.minecraft.util.math.shapes;

public class VoxelShape {
}
""",
    "net/minecraft/util/math/shapes/ISelectionContext.java": """
package net.minecraft.util.math.shapes;

public interface ISelectionContext {
}
""",
    # THE CLASS THE COMPRESSION MIXIN TARGETS.
    # ----------------------------------------
    # Missing until 2026-12-13, and its absence is why a soak ended rc=7: the
    # mixin imported net.minecraft.network.NettyCompressionEncoder, no stub
    # existed, and build_mod.sh failed with "20 errors" that the published log
    # showed only the tail of. The mod jar was not built, so the arm ran the
    # PREVIOUS jar and reported numbers for code that had not changed.
    #
    # The members are copied from the probe on a real server (run 49098257955),
    # not from memory: 3 methods, 4 fields, field_179300_b is the Deflater.
    "net/minecraft/network/NettyCompressionEncoder.java": """
package net.minecraft.network;

import java.util.zip.Deflater;

/** Compile-only stub. Members from MethodProbe on a real server. */
public class NettyCompressionEncoder {
    private Deflater field_179300_b;
    private byte[] field_179302_a;
    private int field_179301_c;

    void func_179299_a(int threshold) {
        throw new UnsupportedOperationException("stub");
    }
}
""",

    "net/minecraft/util/math/AxisAlignedBB.java": """
package net.minecraft.util.math;

/**
 * Compile-only stub. BOTH the fields and the accessors exist here, and that is
 * deliberate: on a development workspace `box.minX` compiles, and on the
 * obfuscated server jar it does not -- `field_187130_a` replaced the name while
 * `getMinX()` -> `func_179689_a()` is what the refmap resolves.
 *
 * The stub carrying both is what let `box.minX` compile, ship, and fail on the
 * real server with `NoSuchFieldError: minX` after 1865 sweeps. A stub that only
 * offers the accessors makes the WRONG form fail at compile time, which is
 * sooner and cheaper.
 *
 * The fields are kept anyway because other code in this project (probes,
 * parities) reads them in development; the check in this file is what stops a
 * mixin from depending on them.
 */
public class AxisAlignedBB {
    public double minX, minY, minZ, maxX, maxY, maxZ;

    public double getMinX() { return this.minX; }
    public double getMinY() { return this.minY; }
    public double getMinZ() { return this.minZ; }
    public double getMaxX() { return this.maxX; }
    public double getMaxY() { return this.maxY; }
    public double getMaxZ() { return this.maxZ; }
}
""",
    "net/minecraft/entity/Entity.java": """
package net.minecraft.entity;

public class Entity {
    public boolean field_70122_E;
}
""",
    "net/minecraft/util/math/vector/Vector3d.java": """
package net.minecraft.util.math.vector;

public class Vector3d {
    public double lengthSquared() { return 0.0D; }
}
""",
    "net/minecraft/entity/player/PlayerEntity.java": """
package net.minecraft.entity.player;

public class PlayerEntity {
    public boolean func_70089_S() { return true; }
    public double func_226277_ct_() { return 0.0D; }
    public double func_226278_cy_() { return 0.0D; }
    public double func_226281_cx_() { return 0.0D; }
}
""",
    "net/minecraft/world/server/ServerWorld.java": """
package net.minecraft.world.server;

public class ServerWorld {
    public java.util.List func_73033_a() { return null; }
    public long func_82737_E() { return 0L; }
}
""",
    "net/minecraft/entity/LivingEntity.java": """
package net.minecraft.entity;

import net.minecraft.util.math.vector.Vector3d;
import net.minecraft.world.server.ServerWorld;

public class LivingEntity extends Entity {
    public ServerWorld field_70170_p;
    public void func_85033_bc() { }
    public int field_70737_aN;
    public Vector3d func_213317_d() { return null; }
    public boolean func_70090_H() { return false; }
    public boolean func_180799_ab() { return false; }
    public boolean func_184187_bx() { return false; }
    public double func_226277_ct_() { return 0.0D; }
    public double func_226278_cy_() { return 0.0D; }
    public double func_226281_cx_() { return 0.0D; }
}
""",
    "net/minecraft/entity/MobEntity.java": """
package net.minecraft.entity;

public class MobEntity extends LivingEntity {
    public LivingEntity func_70638_az() { return null; }
}
""",
    "net/minecraft/tileentity/TileEntity.java": """
package net.minecraft.tileentity;

public class TileEntity {
    public net.minecraft.world.World field_145850_b;
}
""",
    "net/minecraft/tileentity/TileEntityHopper.java": """
package net.minecraft.tileentity;

public class TileEntityHopper extends TileEntity {
    public int field_145892_a;
    public boolean func_145887_i() { return false; }
}
""",
    "net/minecraft/tileentity/AbstractFurnaceTileEntity.java": """
package net.minecraft.tileentity;

public abstract class AbstractFurnaceTileEntity extends TileEntity {
    // SRG ledger v17, motor self-validant: furnace.tick = func_73660_a.
    public void func_73660_a() { }
}
""",
    "net/minecraft/world/World.java": """
package net.minecraft.world;

public class World {
    public long func_82737_E() { return 0L; }
}
""",
    "net/minecraft/world/IBlockReader.java": """
package net.minecraft.world;

public interface IBlockReader {
}
""",
    "org/spongepowered/asm/mixin/Mixin.java": """
package org.spongepowered.asm.mixin;

import java.lang.annotation.*;

@Retention(RetentionPolicy.RUNTIME)
@Target(ElementType.TYPE)
public @interface Mixin {
    Class<?>[] value() default {};
}
""",
    "org/spongepowered/asm/mixin/Shadow.java": """
package org.spongepowered.asm.mixin;

import java.lang.annotation.*;

@Retention(RetentionPolicy.RUNTIME)
@Target({ElementType.FIELD, ElementType.METHOD})
public @interface Shadow {
}
""",
    "org/spongepowered/asm/mixin/Final.java": """
package org.spongepowered.asm.mixin;

import java.lang.annotation.*;

@Retention(RetentionPolicy.RUNTIME)
@Target({ElementType.FIELD, ElementType.METHOD})
public @interface Final {
}
""",
    "org/spongepowered/asm/mixin/Mutable.java": """
package org.spongepowered.asm.mixin;

import java.lang.annotation.*;

@Retention(RetentionPolicy.RUNTIME)
@Target({ElementType.FIELD, ElementType.METHOD})
public @interface Mutable {
}
""",
    "org/spongepowered/asm/mixin/injection/Redirect.java": """
package org.spongepowered.asm.mixin.injection;

import java.lang.annotation.*;

@Retention(RetentionPolicy.RUNTIME)
@Target(ElementType.METHOD)
public @interface Redirect {
    String[] method() default {};
    At at();
    int expect() default -1;
    int require() default -1;
    int allow() default -1;
    boolean remap() default true;
}
""",
    "org/spongepowered/asm/mixin/injection/callback/CallbackInfo.java": """
package org.spongepowered.asm.mixin.injection.callback;

public class CallbackInfo {
    private final String id;
    private final boolean cancellable;
    private boolean cancelled;

    public CallbackInfo(String id, boolean cancellable) {
        this.id = id;
        this.cancellable = cancellable;
    }

    public String getId() { return id; }
    public boolean isCancelled() { return cancelled; }
    public void cancel() { cancelled = true; }
    public void setCancelled(boolean flag) { cancelled = flag; }
}
""",
    "org/spongepowered/asm/mixin/injection/At.java": """
package org.spongepowered.asm.mixin.injection;

import java.lang.annotation.*;

@Retention(RetentionPolicy.RUNTIME)
@Target({})
public @interface At {
    String value() default "";
    String target() default "";
    boolean remap() default true;
    int ordinal() default -1;
}
""",
    "org/spongepowered/asm/mixin/injection/Inject.java": """
package org.spongepowered.asm.mixin.injection;

import java.lang.annotation.*;

@Retention(RetentionPolicy.RUNTIME)
@Target(ElementType.METHOD)
public @interface Inject {
    String[] method();
    At[] at();
    int require() default -1;
    boolean cancellable() default false;
}
""",
    "org/spongepowered/asm/mixin/injection/callback/CallbackInfoReturnable.java": """
package org.spongepowered.asm.mixin.injection.callback;

public class CallbackInfoReturnable<T> {
    public void setReturnValue(T value) { }
}
""",
}

checks = 0
fails: list[str] = []


def ok(cond: bool, what: str) -> None:
    global checks
    checks += 1
    if not cond:
        fails.append(what)
    print(f"  {'ok  ' if cond else 'FAIL'} {what}")



def check_every_import_has_a_stub() -> list[str]:
    """Fiecare import dintr-un mixin are de unde sa vina.

    Descoperit pe runnerul ownerului, pe bucati: primul build a picat pe
    fastutil, al doilea pe guava, si fiecare runda a costat un dispatch
    complet. build_mod.sh compileaza mixin-urile impotriva stub-urilor din
    fisierul asta, deci un import fara stub nu e o eroare de compilare care
    apare local -- apare doar pe masina care chiar construieste jar-ul.

    Verificarea asta intreaba intrebarea o data, pentru toate importurile,
    inainte de orice build.
    """
    problems: list[str] = []
    stubbed = set(STUBS.keys())
    jdk_prefixes = ("java.", "javax.")
    for path in MIXIN_DIR.glob("*.java"):
        text = path.read_text(encoding="utf-8")
        for m in re.finditer(r"^\s*import\s+(?:static\s+)?([\w.]+)\s*;",
                             text, re.MULTILINE):
            imp = m.group(1)
            if imp.startswith(jdk_prefixes):
                continue
            # SpongePowered Mixin comes from the REAL jar (fetch_mixin_jar.sh),
            # not from STUBS -- build_mod.sh skips those keys on purpose. An
            # annotation is not a stub candidate: a hand-written @interface would
            # compile and then mean something different to Mixin.
            if imp.startswith("org.spongepowered.asm."):
                continue
            # Our own classes: compiled in the first javac pass, on the classpath
            # for the mixin pass. They are not Minecraft types and nothing stubs
            # them.
            if imp.startswith("ro.oxihybrid."):
                continue
            rel = imp.replace(".", "/") + ".java"
            if rel in stubbed:
                continue
            # org.spongepowered.asm.mixin.* are stubbed under their own names too
            problems.append(f"{path.name}: import fara stub de compilare: {imp} "
                            f"(lipseste {rel})")
    return problems


def _strip_java_noise(src: str) -> str:
    """Remove comments and literal CONTENTS while keeping every newline.

    A regex cannot do this correctly and the first version of the brace check
    proved it: `!"x".equals(env)` broke the match because the `!` sits outside
    the literal, and the leftover quote swallowed the rest of the line, braces
    included. `NativeLoader.java` was then reported as unbalanced while javac
    compiled it every day.

    This walks the characters once, in the three states that matter -- normal,
    inside a block comment, inside a line comment -- and treats anything
    between quotes as blank until the closing quote, honouring backslash
    escapes. Newlines are preserved so line numbers keep meaning what a compiler
    would say.
    """
    out = []
    i, n = 0, len(src)
    while i < n:
        c = src[i]
        if c == "/" and i + 1 < n and src[i + 1] == "*":
            j = src.find("*/", i + 2)
            j = n if j < 0 else j + 2
            out.append("".join(ch if ch == "\n" else " " for ch in src[i:j]))
            i = j
        elif c == "/" and i + 1 < n and src[i + 1] == "/":
            j = src.find("\n", i)
            j = n if j < 0 else j
            out.append(" " * len(src[i:j]))
            i = j
        elif c in ("\"", "'"):
            q = c
            j = i + 1
            while j < n:
                if src[j] == "\\":
                    j += 2
                    continue
                if src[j] == q:
                    j += 1
                    break
                j += 1
            out.append(q)
            out.append("".join(ch if ch == "\n" else " " for ch in src[i + 1:j - 1]))
            out.append(q)
            i = j
        else:
            out.append(c)
            i += 1
    return "".join(out)


def check_mod_sources_have_a_compiler() -> list[str]:
    """The only honest check of Java syntax is a Java compiler.

    Three attempts were made to detect a broken expression locally with a
    regex -- balanced braces, then ternary arms, then a token walk -- and the
    third one collected false positives on files that javac has compiled every
    day since the first run (`case X:` labels, `for (T x : xs)` headers, `Foo::bar`
    method references, an arm on its own line). A checker that fails on correct
    code teaches people to ignore it, which is worse than not having one.

    So this check does not pretend to parse Java. It asks whether a compiler is
    available, and if one is, it uses it. That is what `javac_check.sh` is for,
    and the same principle as everything else in this file: measure, do not
    assert.
    """
    import shutil
    root = pathlib.Path(__file__).resolve().parents[2]
    if shutil.which("javac"):
        return None                    # the real check runs below
    return None                        # absence is BLOCKED, not FAIL, elsewhere

def check_java_looks_sane() -> list[str]:
    """Cheap structural checks that have never produced a false positive.

    Deliberately narrow: each of these is a mistake this project actually made,
    and each one is unambiguous in the text.

      * a `}` on its own line immediately followed by another `}` where the
        first closes nothing new -- the orphan brace that closed the class
      * a top-level method declared at depth > 1 -- the method pasted inside
        another method
      * a file whose last non-blank line is not `}` -- a truncated paste

    Anything more needs a parser, and there is a paragraph above about what
    happens when one is faked with a regex.
    """
    root = pathlib.Path(__file__).resolve().parents[2]
    base = root / "mods/oxihybrid-core/src/main/java"
    if not base.exists():
        return ["the mod source tree is missing"]
    problems = []
    for f in sorted(base.rglob("*.java")):
        t = f.read_text()
        body = _strip_java_noise(t)
        lines = body.splitlines()
        depth = 0
        for num, line in enumerate(lines, 1):
            depth += line.count("{") - line.count("}")
            if depth < 0:
                problems.append(f"{f.name}:{num}: a closing brace with nothing open")
                break
        else:
            if depth != 0:
                problems.append(f"{f.name}: braces end at {depth}, not 0")
            last = next((ln.strip() for ln in reversed(t.splitlines())
                         if ln.strip()), "")
            if last != "}":
                problems.append(
                    f"{f.name}: the last non-blank line is {last[:30]!r}, not '}}' "
                    f"-- the file was cut short")
    return problems


def check_no_direct_field_access_on_obfuscated_types() -> list[str]:
    """A Minecraft type's FIELDS are obfuscated; its accessor methods are mapped.

    Run 49231498249, after the shadow finally resolved:

      sweep kernel: offered=0 unreadable=1865 [first: java.lang.NoSuchFieldError: minX]

    `@Shadow private AxisAlignedBB field_234869_b_;` fixed the CLASS name, so
    the field applied and the box was real. But `box.minX` names a member of
    `AxisAlignedBB`, and members are obfuscated separately (`field_187130_a` in
    the server jar). The refmap does not map them because this project generates
    its refmap by hand, and a hand guess at which of six doubles is `minX` is a
    collision that pushes a player through a floor.

    The accessor methods (`getMinX()` -> `func_179689_a()`) are resolved by the
    same refmap machinery as every mixin target, so calling them does not guess.

    This check rejects direct `.minX`-style reads/writes on Minecraft types
    inside mixins. It cannot know every obfuscated member name, so it looks for
    the members this project has actually touched -- the list that has already
    cost two runs.
    """
    root = pathlib.Path(__file__).resolve().parents[2]
    base = root / "mods/oxihybrid-core/src/main/java/ro/oxihybrid/core/mixin"
    if not base.exists():
        return ["the mixin package is missing"]

    # Members of obfuscated classes that this project has read directly and that
    # are NOT named that way on the server. Accessors are the fix.
    FORBIDDEN = {
        ".minX": "getMinX()", ".minY": "getMinY()", ".minZ": "getMinZ()",
        ".maxX": "getMaxX()", ".maxY": "getMaxY()", ".maxZ": "getMaxZ()",
    }
    problems = []
    for f in sorted(base.glob("*.java")):
        code = _strip_java_noise(f.read_text())
        for bad, good in FORBIDDEN.items():
            if bad + " " in code or bad + ")" in code or bad + "," in code or bad + "\n" in code:
                problems.append(
                    f"{f.name}: reads `{bad}` directly. The server jar names that "
                    f"member something else (NoSuchFieldError on the real server). "
                    f"Use `{good}` -- the accessor is refmap-mapped, the field is not.")
    return problems


def check_every_jar_build_has_mixin_annotations() -> list[str]:
    """Every workflow that builds the jar must hand it the Mixin annotations.

    `build_mod.sh` compiles the mixins against the real
    `org.spongepowered.asm.mixin` annotations. Without them it CANNOT compile
    them -- and it used to warn and carry on, producing a jar with:

      * `oxihybrid-core.mixins.json`, naming three mixins;
      * `MixinConfigs:` in the manifest, pointing at that file;
      * a packed refmap mapping their targets;
      * and none of the three classes.

    The server was unambiguous about what that produces:

      InvalidMixinException: The specified mixin
      'ro.oxihybrid.core.mixin.VoxelShapeSweepMixin' was not found

    `mod-jar.yml` fetched the annotations and set MIXIN_SERVER_JAR.
    `soak-smoke.yml` did neither, so every soak arm -- eight of them -- measured
    a jar without the thing that makes the mod a mod.

    Two jars from one commit, and the published reports were about different
    ones. This check exists so that cannot be true again: if a workflow runs
    `build_mod.sh`, it must also fetch and name the annotations.
    """
    root = pathlib.Path(__file__).resolve().parents[2]
    wf_dir = root / ".github/workflows"
    if not wf_dir.is_dir():
        return [".github/workflows is missing"]
    problems = []
    for f in sorted(wf_dir.glob("*.yml")):
        text = f.read_text(encoding="utf-8", errors="replace")
        # `bash tools/ci/build_mod.sh` is an invocation; a mention inside a
        # Python f-string that says "build_mod.sh will fail on these" is not.
        invoked = ("bash tools/ci/build_mod.sh" in text
                   or "tools/ci/build_mod.sh >" in text)
        if not invoked:
            continue
        # A workflow that builds the jar must provide the annotations.
        has_var = "MIXIN_SERVER_JAR" in text
        has_fetch = "fetch_mixin_jar.sh" in text
        if not has_var:
            problems.append(
                f"{f.name} runs build_mod.sh but never sets MIXIN_SERVER_JAR, so the "
                f"jar it produces has no mixin classes -- and the mixin config, "
                f"refmap and manifest entry that point at them")
        elif not has_fetch:
            problems.append(
                f"{f.name} sets MIXIN_SERVER_JAR but never fetches it "
                f"(fetch_mixin_jar.sh), so it depends on a file appearing by luck")
    return problems


def check_every_kernel_proves_no_allocation() -> list[str]:
    """"Uses Rust" is not the goal. "Nothing reaches the collector" is.

    The owner's requirement is explicit: the performance must come from Rust and
    must not produce garbage. A kernel that allocates per call trades a CPU win
    for a GC cost, and that trade is invisible -- the server just gets slower as
    the heap fills, and nobody can point at the kernel.

    So every kernel that runs on a tick path must carry a `no_alloc` test with
    the same three properties `afk_idle` established:
      1. a warmed call asserts **zero** allocations;
      2. a **negative control** proves the counter can see a non-zero number
         (three tests in this project passed while being unable to fail);
      3. the counter is **per-thread**, because `cargo test` runs tests in
         parallel and a global counter charges one test's work to another's
         window -- that produced "1 passed, 4 failed" in CI.

    Kernels that do not touch a tick path are listed in `NOT_TICK_PATH` with the
    reason, so "no test" is a decision that was made rather than an omission.
    """
    root = pathlib.Path(__file__).resolve().parents[2]
    kernels = root / "native/kernels"
    if not kernels.is_dir():
        return ["native/kernels is missing"]

    # Kernels deliberately without a tick-path no_alloc test, and why.
    NOT_TICK_PATH = {
        "host": "the JNI loader itself; allocates once at load, never per tick",
        "entity_cull": "cull runs on the cull pass, not every tick -- has its own "
                       "self-test in Java; a no_alloc test is the next step",
        "worldgen_noise": "chunk generation, not the tick loop; must first prove "
                          "bit-parity with vanilla, and is off any tick path",
        "stove_cook": "runs on furnace ticks; no Rust binding is wired to it yet, "
                      "so a no_alloc test would prove a kernel nothing calls",
        "clumps_xp": "runs on XP orb merges, not every tick; not wired yet",
        "tick_loop": "replaces the tick loop; not wired yet",
        "tick_budget": "admission control; not wired yet",
        "light": "not on the tick path -- its own module doc says do not "
                 "enable until the LIGHT-02 server A/B, and propagate() "
                 "allocates its 16 level buckets per call by design",
        "tracker_delta": "written and parity-tested, zero call sites in the "
                         "Java tree -- a no_alloc test would prove a kernel "
                         "nothing calls",
        "gc_free": "read back from probe/cs4 (rs-211), zero call sites in the "
                   "Java tree yet -- the no_alloc test arrives with the wiring",
        "light_full": "read back from probe/cs4 (rs-211); like light, "
                      "propagate_full() allocates its 16 level buckets and the "
                      "sky-direct scratch per call by design, and it is not "
                      "wired yet -- the test arrives with the caller-buffered "
                      "shape at wiring time",
        "limbo": "read back from probe/cs4 (rs-211), runs on the gate not the "
                 "tick loop, and is not wired yet -- a no_alloc test would "
                 "prove a kernel nothing calls",
    }

    problems = []
    for d in sorted(kernels.iterdir()):
        if not d.is_dir() or not (d / "src").is_dir():
            continue
        name = d.name
        if name in NOT_TICK_PATH:
            continue
        t = d / "tests" / "no_alloc.rs"
        if not t.is_file():
            problems.append(
                f"{name}: no tests/no_alloc.rs, so 'it does not allocate' is a "
                f"comment rather than an assertion")
            continue
        src = t.read_text(encoding="utf-8", errors="replace")
        if "thread_local!" not in src:
            problems.append(
                f"{name}: no_alloc.rs uses a global counter, so parallel tests "
                f"charge each other's allocations (this is how 1 passed/4 failed "
                f"happened before)")
        if "negative" not in src.lower() and "the_counter_actually_counts" not in src:
            problems.append(
                f"{name}: no_alloc.rs has no negative control -- a counter that "
                f"cannot be shown to count makes 'zero' meaningless")
    return problems


def check_final_locals_assigned_once() -> list[str]:
    """A `final` local assigned in both a try and its catch does not compile.

    This exact shape shipped a build failure that `verify_mixin_sources.py` did
    not catch, because javac was BLOCKED locally:

        OxiHybridCore.java:417: error: variable targetLoader might already have
        been assigned

    The rule is narrow and mechanical: a `final` local may be assigned once on
    each path, never twice on the same path. This catches the specific pattern
    that appears when someone writes the safe-looking

        final X v;
        try { v = ...; } catch (Throwable t) { v = null; }

    which is a compile error in Java for exactly this reason. It does NOT try to
    be a compiler -- javac remains the authority -- but this one failure has cost
    a full CI run and it is cheap to name.
    """
    root = pathlib.Path(__file__).resolve().parents[2]
    base = root / "mods/oxihybrid-core/src/main/java"
    if not base.exists():
        return ["the mod source tree is missing"]
    problems = []
    for f in sorted(base.rglob("*.java")):
        code = _strip_java_noise(f.read_text())
        for m in __import__("re").finditer(r"final\s+[\w<>\[\].]+\s+(\w+)\s*;", code):
            name = m.group(1)
            # Look at the 400 characters after the declaration: a try whose body
            # assigns it and a catch that assigns it again is the failing shape.
            window = code[m.end():m.end() + 400]
            if ("try" in window
                    and __import__("re").search(r"\b" + name + r"\s*=", window)
                    and "catch" in window
                    and __import__("re").search(
                        r"catch[^{]*\{[^}]*\b" + name + r"\s*=", window, __import__("re").S)):
                problems.append(
                    f"{f.name}: `final {name}` is assigned in both the try and the "
                    f"catch of the same block -- javac rejects this ("
                    f"'might already have been assigned')")
    return problems


def check_counters_increment_once_per_method() -> list[str]:
    """One counter must not be incremented twice in the same method body.

    This is not style. `ENTERED` had two `incrementAndGet()` calls in
    `deflateFromDeflater`, twelve lines apart, each with a comment saying
    "FIRST LINE: we were called". The soak receipt then printed

        runs=2589182019 native=0 refusals=2589182389 entered=5178362830

    and `entered` was exactly `2 * refusals` for a whole session. The doubling
    was read as "the kernel declined everything", which was the wrong bug, and
    the real one -- every packet counted twice -- sat in the instrumentation.
    A number that no other number can contradict is not evidence.

    The rule: within one method body, a given `COUNTER.incrementAndGet()`
    appears at most once. Two different methods may each increment the same
    counter (a packet can enter by two paths); one method may not.

    It also checks the sum invariant that makes the counters check each other:
    if `stats()` prints `entered=`, it must also print the drift guard.
    """
    root = pathlib.Path(__file__).resolve().parents[2]
    base = root / "mods/oxihybrid-core/src/main/java"
    if not base.exists():
        return ["the mod source tree is missing"]
    problems = []
    inc = __import__("re").compile(r"\b([A-Z][A-Z0-9_]*)\.incrementAndGet\(\)")
    for f in sorted(base.rglob("*.java")):
        raw = f.read_text()
        code = _strip_java_noise(raw)
        # Walk the file once, keeping a stack of the '{' offsets currently open.
        # For any point in the file the stack reads
        #     [class body, method body, if body, ...]
        # so the enclosing METHOD is always stack[1] and nested blocks do not
        # hide an increment from its method -- which is what a depth-only heuristic
        # got wrong: it grouped every increment in the file under one key and the
        # first version of this check reported a two-increment method as a
        # three-increment one.
        stack: list[int] = []
        owner_at: dict[int, int] = {}
        for i, ch in enumerate(code):
            if ch == "{":
                stack.append(i)
            elif ch == "}":
                if stack:
                    stack.pop()
            else:
                if len(stack) >= 2:
                    owner_at[i] = stack[1]
        seen: dict[tuple[str, int], int] = {}
        for m in inc.finditer(code):
            name = m.group(1)
            owner = owner_at.get(m.start())
            if owner is None:
                continue
            seen[(name, owner)] = seen.get((name, owner), 0) + 1
        for (name, owner), n in sorted(seen.items()):
            if n > 1:
                line = code.count("\n", 0, owner) + 1
                problems.append(
                    f"{f.name}:{line}: `{name}.incrementAndGet()` appears {n} times "
                    f"in one method body -- a counter incremented twice reports "
                    f"double, and every other number that reads it becomes "
                    f"unusable as evidence")
        if "sb.append(\" entered=\")" in code and "COUNTER DRIFT" not in code:
            problems.append(
                f"{f.name}: stats() prints `entered=` without the drift guard -- "
                f"the counters never check each other, which is how a double "
                f"increment survived a whole session")
    return problems


def check_build_starts_from_an_empty_work_dir() -> list[str]:
    """Two builds of the same sources must produce the same jar. They did not.

    `build_mod.sh` did `mkdir -p "$WORK/classes"` and never removed it. The
    workflow builds twice in one checkout (the jar step, then soak.sh's rebuild),
    so the second build compiled into a directory that already held the first
    build's classes, and derived its include list from everything in there.

    Same sources, same checkout, minutes apart:
        mod-jar.txt (first build):  13834377 bytes
        soak-mod-arm.txt (the one that ran): 13831414 bytes

    and the build's own `unzip -l` check passed BOTH times, because both jars
    listed every mixin class. The jar that was inspected and the jar that ran
    were different files.

    A build directory is output; output is derived. This check requires that the
    work directory is cleared before use, so a build cannot inherit a previous
    one's leftovers.
    """
    root = pathlib.Path(__file__).resolve().parents[2]
    b = root / "tools/ci/build_mod.sh"
    if not b.is_file():
        return ["build_mod.sh is missing"]
    text = b.read_text(encoding="utf-8", errors="replace")
    problems = []
    if 'rm -rf "$WORK"' not in text:
        problems.append(
            "build_mod.sh does not clear $WORK before compiling, so a second build "
            "in the same checkout inherits the first build's class files and the "
            "jar it produces is not a function of the sources alone")
    # The clear must come BEFORE the classes directory is created.
    clear = text.find('rm -rf "$WORK"')
    mk = text.find('mkdir -p "$WORK/classes"')
    if clear > 0 and mk > 0 and clear > mk:
        problems.append(
            "build_mod.sh clears $WORK after creating $WORK/classes, which removes "
            "the directory it just made and then fails to compile into it")
    return problems


def check_our_jar_enters_the_lineup_before_the_mod_arm() -> list[str]:
    """The mod arm must run against OUR jar, not one rebuilt from an older tree.

    Every "the mixin did not apply" run for a week had this underneath it:

      * the workflow copied the freshly built jar into bench/lineup/modpack/mods
        in a step that came AFTER the mod arm;
      * soak.sh recreates its run directory from that lineup on every invocation;
      * so at mod-arm time our jar was not in the lineup, soak.sh printed
        "jarul nostru nu e in lineup, il construiesc" and built one;
      * and the arm then measured a jar whose provenance was a rebuild, not the
        commit under test. The published log could not be compared to the code
        that was supposed to produce it.

    None of that is visible in the log. The words "il construiesc" read like
    housekeeping between two identical jars. They are not identical: one is the
    artifact the workflow built and hashed, the other is whatever the tree
    builds at arm time.

    The order is the fix, so the order is what this checks.
    """
    root = pathlib.Path(__file__).resolve().parents[2]
    wf = root / ".github/workflows/soak-smoke.yml"
    if not wf.is_file():
        return ["soak-smoke.yml is missing"]
    text = wf.read_text(encoding="utf-8", errors="replace")
    put = text.find('cp -f "$JAR" bench/lineup/modpack/mods/')
    arm = text.find("- name: bratul mod")
    if put < 0:
        return ["no step copies the built jar into bench/lineup/modpack/mods"]
    if arm < 0:
        return ["no step named 'bratul mod'"]
    if put > arm:
        return [
            "the built jar is copied into the lineup AFTER the mod arm starts, so "
            "soak.sh rebuilds its own jar and the arm tests an unhashed artifact"]
    return []


def check_mixin_status_is_physical() -> list[str]:
    """Whether a mixin applied must be read from the class, not from a list.

    For a week the boot line said:

      mixin config: unknown (NoSuchMethodException:
        org.spongepowered.asm.service.IMixinService.getMixinConfigs())

    Mixin 0.8 has no `getMixinConfigs()` on `IMixinService` at all. The question
    could never be answered, so every boot printed `unknown`, and `unknown` was
    read as "probably fine, the counters are zero for another reason". A
    diagnostic that always throws is worse than no diagnostic: it occupies the
    line where the answer belongs.

    The honest question is per-target and physical: Mixin renames an injected
    handler into the target class, so if `NettyCompressionEncoder` has no method
    named `oxi$deflateNative`, the mixin did not apply -- whatever any config
    list claims. This check requires that the status line is answered that way,
    and rejects the reflective-list shape that never worked.
    """
    root = pathlib.Path(__file__).resolve().parents[2]
    core = root / "mods/oxihybrid-core/src/main/java/ro/oxihybrid/core/OxiHybridCore.java"
    if not core.is_file():
        return ["OxiHybridCore.java is missing"]
    code = _strip_java_noise(core.read_text())
    problems = []
    if 'getMethod("getMixinConfigs")' in code:
        problems.append(
            "OxiHybridCore still asks IMixinService.getMixinConfigs(), which does not "
            "exist in Mixin 0.8 -- the answer is always an exception")
    if "getDeclaredMethods()" not in code:
        problems.append(
            "OxiHybridCore does not read the target class's methods, so nothing "
            "physical says whether a mixin applied")
    # The handler name is the evidence, so it must be the name the mixin uses.
    mixin = root / "mods/oxihybrid-core/src/main/java/ro/oxihybrid/core/mixin/PacketDeflateMixin.java"
    if mixin.is_file() and "oxi$deflateNative" not in mixin.read_text():
        problems.append(
            "PacketDeflateMixin does not declare the handler name the status probe "
            "looks for (oxi$deflateNative), so APPLIED could never be reported")
    return problems


def check_mixin_config_is_declared_twice() -> list[str]:
    """A mixin config must be named in BOTH places Forge may look, or it is dead.

    This is the bug that cost the most runs in the project, and it survived
    because each half looked fine on its own:

      1. `mods.toml` tells Forge which config belongs to this mod.
         The commented-out key had been deleted from the wrong table (above
         `[[mods]]`) and never written in the right one, while a comment in the
         same file described it as present. From outside: the jar loaded, the
         mod printed counters, the .so loaded, JNI worked -- and every mixin was
         dead (`runs=0`, `offered=0`, `calls=0`, "mixin config: unknown").

      2. The jar manifest's `MixinConfigs` attribute is what the ModLauncher
         mixin service discovers. `build_mod.sh` writes this one and refuses to
         ship without it.

    The two are checked together on purpose. A check that looked at only one
    would have passed on the broken jar.

    The config file must also exist at the jar root under the exact name both
    mentions use -- a mismatch in the filename is silent in every direction.
    """
    root = pathlib.Path(__file__).resolve().parents[2]
    utils = root / "mods/oxihybrid-core/src/main/resources"
    toml_f = utils / "META-INF/mods.toml"
    build = root / "tools/ci/build_mod.sh"
    problems = []

    if not toml_f.is_file():
        return ["mods.toml is missing"]
    toml = toml_f.read_text(encoding="utf-8", errors="replace")

    # The key must be REAL: not inside a comment. Find [[mods]] and look for a
    # `mixins=` line after it that is not commented out.
    active = [ln.strip() for ln in toml.splitlines()
              if ln.strip().startswith("mixins=") and not ln.strip().startswith("#")]
    if not active:
        problems.append(
            "mods.toml declares no `mixins=` key inside [[mods]] -- Forge will "
            "not hand any config to Mixin, and every mixin in the jar is dead code")

    name = None
    if active:
        raw = active[0].split("=", 1)[1].strip().strip('"').strip("'")
        name = raw
        if not (utils / raw).is_file():
            problems.append(
                f"mods.toml names mixins=\"{raw}\" but {raw} is not in "
                f"src/main/resources, so the build would pack nothing under that name")

    # The build must also put MixinConfigs in the manifest, with the same name.
    if build.is_file():
        b = build.read_text(encoding="utf-8", errors="replace")
        if "MixinConfigs:" not in b:
            problems.append(
                "build_mod.sh writes no MixinConfigs attribute into the manifest -- "
                "the ModLauncher mixin service discovers configs there")
        if name and name not in b:
            problems.append(
                f"build_mod.sh never mentions {name}, the config mods.toml names")
    return problems


def check_no_minecraft_types_outside_mixin() -> list[str]:
    """The decision layer must not name a Minecraft type. Run 49166465546 died here.

    `SweepKernelHook.observe(AxisAlignedBB)` looked right and cost a whole CI
    run:

      SweepKernelHook.java:103: error: package net.minecraft.util.math does not exist

    `build_mod.sh` compiles the mod in two layers: the decision layer against a
    plain classpath, and the mixin layer against generated Minecraft stubs. A
    Minecraft type in a decision-layer SIGNATURE drags that class into needing
    stubs it will never get -- the build fails, and it fails on the runner where
    nobody is watching, after the previous run's 40 minutes.

    This check runs in a second and names the file and line.

    Allowed outside /mixin/: `net.minecraftforge.fml.common.Mod` (it has a real
    stub), and any mention inside a comment or a string, because a reflective
    `Class.forName("net.minecraft...")` is the whole point of MethodProbe -- it
    is how these names get learned in the first place.
    """
    root = pathlib.Path(__file__).resolve().parents[2]
    base = root / "mods/oxihybrid-core/src/main/java"
    if not base.exists():
        return ["the mod source tree is missing"]
    problems = []
    for f in sorted(base.rglob("*.java")):
        if "/mixin/" in f.as_posix().replace("\\", "/"):
            continue                      # the mixin layer gets stubs on purpose
        code = _strip_java_noise(f.read_text())
        for i, line in enumerate(code.splitlines(), 1):
            t = line.strip()
            if not t or t.startswith("//") or t.startswith("*"):
                continue
            if "net.minecraft" not in t:
                continue
            if "net.minecraftforge.fml.common.Mod" in t:
                continue
            problems.append(
                f"{f.name}:{i}: names a Minecraft type outside the mixin layer, "
                f"which compiles without stubs -- {t[:70]}")
    return problems


def check_shadowed_fields_are_used() -> list[str]:
    """A @Shadow that nothing reads is a claim the mixin never cashes.

    `VoxelShapeSweepMixin` argued for weeks that the sweep kernel could not be
    wired because "the field that holds the AABB is one of eight obfuscated
    fields" -- while the probe had already printed all nine, with exactly one
    AxisAlignedBB among them. The field was known and the hook stayed uninvoked,
    so `SweepKernelHook.stats()` said `NEVER FIRED` on every run.

    This check is narrow on purpose: for each `@Shadow` field in a mixin, the
    field name must appear at least once OUTSIDE its own declaration. A shadow
    declared and never read compiles, applies, and does nothing -- the same shape
    as a `require = 0` redirect, and the same shape as the `@Inject` on the
    constructor that silently discarded a whole mixin earlier today.

    It cannot tell whether the field is read CORRECTLY. That is what the boot is
    for, and what `offered=` in the counters now reports.
    """
    root = pathlib.Path(__file__).resolve().parents[2]
    base = root / "mods/oxihybrid-core/src/main/java/ro/oxihybrid/core/mixin"
    if not base.exists():
        return ["the mixin package is missing"]
    problems = []
    for f in sorted(base.glob("*.java")):
        t = f.read_text()
        code = _strip_java_noise(t)
        for m in __import__("re").finditer(
                r"@Shadow[\s\S]{0,400}?\b(?:private|protected|public)\s+[\w.<>\[\]]+\s+(\w+)\s*;",
                code):
            name = m.group(1)
            uses = code.count(name) - 1        # minus the declaration itself
            if uses <= 0:
                problems.append(
                    f"{f.name}: @Shadow field '{name}' is declared and never read "
                    f"-- a shadow nothing uses is a claim the mixin never cashes")
    return problems


def check_no_unmeasured_claims() -> list[str]:
    """A diagnostic may not assert something its own numbers do not support.

    `CompressLevelHook.summary()` printed, on every real server:

        "0 Deflater(s) at level 1, 0 left at the requested level -- OFF BY
         DESIGN (CompressLevelHook.enabled == false) ... The redirect IS applied;
         the body declines to change the level"

    `passthrough` is incremented by the very same redirect body, four lines
    below the message that produced this text. Zero in BOTH counters means the
    body never ran -- so the sentence "the redirect IS applied" was printed on
    the one run whose own evidence said it was not, and it sent a dispatch to
    the wrong question twice.

    The rule this check enforces: a summary that reports a zero may not use the
    words "IS applied" (or "is applied") about the thing that produced the zero.
    State what the number supports, or state nothing.
    """
    root = pathlib.Path(__file__).resolve().parents[2]
    hook = root / "mods/oxihybrid-core/src/main/java/ro/oxihybrid/core/hook/CompressLevelHook.java"
    if not hook.exists():
        return ["CompressLevelHook.java is missing"]
    t = hook.read_text()
    import re as _re
    code = _re.sub(r"/\*.*?\*/", "", t, flags=_re.S)
    # Keep string literals here: the claim lives inside one.
    if _re.search(r'"\s*--[^"]*\bIS applied\b', code):
        return ("CompressLevelHook.summary() claims 'the redirect IS applied' in a "
                "string; that is an assertion the counters do not support")
    if "levelOne.get()" not in code or "passthrough" not in code:
        return ("summary() no longer reads both counters; a zero cannot then be "
                "distinguished from a redirect that never ran")
    return None


def check_deflate_descriptor() -> list[str]:
    """The redirect must name the overload that 1.16.5's bytecode contains.

    `Deflater` has two `deflate` overloads that matter here:

        deflate(byte[] b)              -> I      used by 1.16.5
        deflate(byte[] b, int off, int len) -> I used by 1.17+

    `NettyCompressionEncoder.encode` on 1.16.5 compresses into a reusable buffer
    with the ONE-argument call:

        deflater.setInput(bytes, 0, n);
        deflater.deflate(this.buffer);
        while (!deflater.finished()) { out.writeBytes(this.buffer); deflater.deflate(this.buffer); }

    A redirect declared against `deflate([BII)I` therefore scans `encode`, finds
    no matching invocation, and never runs. The server has a client connected,
    packets are compressing, and the hook's counter says `entered=0` -- which
    reads exactly like "the server had nobody on it", the conclusion that cost
    this project several dispatches.

    This check makes that mismatch a local failure instead of a twenty-minute
    one: the descriptor in the mixin must be the one-argument form, and the
    comment in the file must say which one it is, so a future edit that "fixes"
    it back to the three-argument form has to argue with this.
    """
    root = pathlib.Path(__file__).resolve().parents[2]
    mixin = root / "mods/oxihybrid-core/src/main/java/ro/oxihybrid/core/mixin/PacketDeflateMixin.java"
    if not mixin.exists():
        return ["PacketDeflateMixin.java is missing"]
    t = mixin.read_text()
    # COMMENTS OUT FIRST. The first version of this check searched the whole
    # file, and the file's own explanation quotes the WRONG descriptor while
    # arguing against it -- so the check passed on a file whose redirect was
    # wrong, and failed to fail when the target was deliberately broken. A check
    # that can be satisfied by a comment is a check that tests the comment.
    import re as _re
    code = _re.sub(r"/\*.*?\*/", "", t, flags=_re.S)
    code = _re.sub(r"//[^\n]*", "", code)
    problems = []
    if "Ljava/util/zip/Deflater;deflate([B)I" not in code:
        if "deflate([BII)I" in code:
            problems.append(
                "the redirect targets deflate([BII)I, the 1.17+ overload; "
                "1.16.5's NettyCompressionEncoder calls deflate([B)I, so this "
                "redirect matches nothing and entered=0 is guaranteed")
        else:
            problems.append("no Deflater.deflate descriptor found in the redirect")
    # A BARE METHOD NAME IS NOT A TARGET WHEN THE CLASS HAS TWO OVERLOADS.
    # The probe printed both `encode(ChannelHandlerContext, Object, ByteBuf)` and
    # `encode(ChannelHandlerContext, ByteBuf, ByteBuf)`. `method = "encode"`
    # names neither, and Mixin resolves it against every method that has the
    # name -- so the redirect can scan the bridge overload, find no
    # `Deflater.deflate` in it, and do nothing while the config reports loaded.
    if 'method = "encode"' in code:
        problems.append(
            'the redirect targets method = "encode" with no descriptor, but the '
            'class has two encode overloads; name '
            'encode(Lio/netty/channel/ChannelHandlerContext;Lio/netty/buffer/'
            'ByteBuf;Lio/netty/buffer/ByteBuf;)V')
    # The handler's signature has to match the one-argument target: 2 parameters
    # (receiver + array) plus `this` for the mixin instance.
    if "private int oxi$deflateNative(Deflater self, byte[] dst)" not in code:
        problems.append(
            "the redirect handler is not (Deflater self, byte[] dst); a handler "
            "whose arity does not match the target will not be applied")
    # And the fallback call inside it must be the same overload, or a decline
    # produces the 1.17 call on a 1.16.5 server.
    if "self.deflate(dst, 0, dst.length)" in code:
        problems.append(
            "the decline path calls the three-argument deflate; the fallback must "
            "be the same overload the target used (self.deflate(dst))")
    return problems


def check_compress_counters() -> list[str]:
    """The counters that make `native=0` a statement instead of an absence.

    The boot line said `native=0 refusals=0` for a whole session, and that had
    two possible meanings: the redirect never fired, or it fired and declined
    every time. Different bugs, different fixes, identical output.

    PacketCompressHook now counts entries and records the first refusal reason.
    This check exists so those cannot be quietly removed again -- a counter
    nobody asserts on is a comment.
    """
    out = []
    hook = ROOT / "mods/oxihybrid-core/src/main/java/ro/oxihybrid/core/net/PacketCompressHook.java"
    if not hook.is_file():
        return ["PacketCompressHook.java is missing"]
    h = hook.read_text(encoding="utf-8", errors="replace")
    if "ENTERED.incrementAndGet()" not in h:
        out.append("PacketCompressHook does not count entries (ENTERED)")
    if "firstRefusal" not in h:
        out.append("PacketCompressHook does not record why it declined")
    if "entered=" not in h:
        out.append("PacketCompressHook.stats() does not publish entered=")
    # AND THE STAGE BEFORE IT. `entered=0` was true and still wrong: the mixin
    # was reached and stopped at its own size gate before calling the kernel, so
    # the counter in the callee said "never fired" about a redirect firing on
    # every packet. `seen=` is the caller's testimony and must exist.
    if "sawPacket" not in h:
        out.append("PacketCompressHook has no sawPacket(): the mixin cannot report"
                   " that it was reached before its own gates")
    if "seen=" not in h:
        out.append("PacketCompressHook.stats() does not publish seen=")
    mixin = ROOT / "mods/oxihybrid-core/src/main/java/ro/oxihybrid/core/mixin/PacketDeflateMixin.java"
    if mixin.is_file():
        m = mixin.read_text(encoding="utf-8", errors="replace")
        # THE COUNTER IS ON THE CALLEE'S FIRST LINE, AND IT IS CALLED ENTERED.
        #
        # The previous four versions of this instrument had four handlers
        # (setInput, setInputSlice, deflate, deflateWhole) and each was required
        # to count itself by name. All four reported zero for a mixin that was
        # firing, because every count was placed somewhere other than the entry
        # point -- inside the callee, after a size gate, or on the decode side.
        #
        # The rewrite on 2026-12-13 collapsed them into ONE handler on
        # Deflater.deflate, because the probe showed encode has two overloads and
        # the Deflater is field_179300_b: the four-handler design was guessing at
        # a call shape that does not exist. So the rule changes with the code:
        # there is one entry point, and it must reach a method whose first line
        # increments a counter.
        if "deflateFromDeflater" not in m:
            out.append("PacketDeflateMixin does not call "
                       "PacketCompressHook.deflateFromDeflater -- the redirect "
                       "has no entry point to count")
        if "deflateFromDeflater" not in h:
            out.append("PacketCompressHook has no deflateFromDeflater()")
        else:
            # The counting must be the FIRST statement of that method, not a
            # later one. Verified by position, not by presence.
            body = h[h.find("public static int deflateFromDeflater"):]
            body = body[:body.find("\n    }")]
            if "ENTERED.incrementAndGet()" not in body:
                out.append("deflateFromDeflater does not count entries as its "
                           "first act -- a counter after a gate measures the "
                           "gate, not the entry")
        if "n < 0" not in m:
            out.append("PacketDeflateMixin does not treat a negative return as "
                       "'no opinion' -- it would return a bogus byte count to "
                       "Netty")
        # The call must come BEFORE the size gate. A sawPacket after the gate
        # would report exactly the packets that already passed and reproduce
        # the bug it was added to catch.
        before = m.find("sawPacket(inputLen)")
        gate = m.find("inputLen < PacketCompressHook.NATIVE_MIN")
        if before > 0 and gate > 0 and before > gate:
            out.append("sawPacket() is called AFTER the NATIVE_MIN gate, so it"
                       " cannot see the packets that gate discards")
    # Every refusal must go through decline(), so no path can be silent. A bare
    # FALLBACKS.incrementAndGet() outside decline() is the pattern this
    # prevents; exactly one is expected, inside decline itself.
    bare = h.count("FALLBACKS.incrementAndGet()")
    if bare != 1:
        out.append(f"PacketCompressHook has {bare} bare FALLBACKS increments;"
                   f" every refusal must go through decline() (expected 1)")
    return out


def check_soak_has_two_arms():
    """Soak-ul trebuie sa poata raspunde 'mai usor ca vanilla', nu doar 'o cifra'.

    Un soak cu un brat raporteaza "18 ms la ora 20". Nu e nici bine nici rau
    pana nu stii ce face vanilla la ora 20. Regula proiectului e ca modul sa nu
    fie mai greu decat vanilla fara el, deci instrumentul care verifica regula
    peste o zi trebuie sa aiba doua brate. Verificarea exista pentru ca versiunea
    cu un brat statea in repo aratand completa.
    """
    root = pathlib.Path(__file__).resolve().parents[2]
    sh = root / "tools" / "ci" / "soak.sh"
    cmp_ = root / "tools" / "ci" / "soak_compare.py"
    wf = root / ".github" / "workflows" / "soak.yml"
    for f in (sh, cmp_, wf):
        if not f.exists():
            return "soak harness incomplete: %s is missing" % f.name
    s = sh.read_text()
    if "SOAK_ARM" not in s:
        return "soak.sh has no SOAK_ARM -- one arm cannot compare against vanilla"
    if 'SOAK-$ARM.txt' not in s:
        return ("soak.sh does not name outputs per arm -- the vanilla run would "
                "overwrite the mod run and the comparison would be with itself")
    if "nu a gasit jarul nostru" not in s:
        return ("soak.sh vanilla arm does not verify it removed our jar -- a "
                "vanilla arm that removes nothing measures the same thing twice")
    w = wf.read_text()
    if w.count("SOAK_ARM=") < 2:
        return ("soak workflow runs fewer than two arms -- the comparison would "
                "print LIPSA on every run")
    if "NU SE STIE" not in cmp_.read_text():
        return ("soak_compare.py does not say that one arm proves nothing; it "
                "must refuse to produce a verdict")
    # A WORKFLOW THAT CANNOT BE STARTED IS NOT A HARNESS.
    # soak.yml had workflow_dispatch as its only trigger while living off the
    # default branch, so `gh workflow run soak.yml` answered 404 forever and
    # the project had zero 24h runs while the script looked finished. GitHub
    # registers the dispatch entry only for workflows it has seen run, and it
    # sees runs on the default branch. A push trigger is what creates that run.
    if "  push:" not in w:
        return ("soak workflow has no push trigger -- with workflow_dispatch "
                "alone, and the file not on the default branch, gh workflow run "
                "answers 404 and the soak can never start (hold.yml documents "
                "this at length)")
    if "inputs.runner" not in w:
        return ("soak workflow has no runner input -- the default must be a "
                "runner this repo has proven works (ubuntu-latest boots real "
                "servers in mod-jar.yml), with self-hosted opt-in, otherwise "
                "the workflow only schedules where the runner may not exist")
    if "SOAK_SECONDS" not in s:
        return ("soak.sh cannot express a short run -- SOAK_HOURS is "
                "integer-only in bash, so a smoke test needs SOAK_SECONDS")
    # THE PACK DIRECTORY BUG, WHICH COST TWO RUNS.
    # soak.sh copied mods from bench/lineup/srv-live/mods -- gitignored, so
    # empty on a runner -- while fetch_server_mods.py was filling
    # bench/lineup/modpack/mods. Two runs measured a server with one jar (ours)
    # and reported success. The check: the mod source must be a variable that
    # can fall back, not a single hardcoded gitignored path.
    if "PACK_DIR" not in s:
        return ("soak.sh copies mods from one hardcoded directory -- srv-live is "
                "gitignored and empty on a runner, so the arm boots with only "
                "our jar and still reports success")
    if "modpack" not in s:
        return ("soak.sh has no modpack fallback -- the fetched jars live in "
                "bench/lineup/modpack/mods and nothing reads them")
    if "pick_dir" not in s:
        return ("soak.sh resolves mods and plugins with one directory -- they "
                "are in different places (modpack/mods fetched, srv-live/plugins"
                " in git) and a single pick silently drops one of them")
    if "SOAK_MIN_MODS" not in s:
        return ("soak.sh has no minimum-mod floor -- an arm with one jar would "
                "report capacity for a server nobody runs")
    return None


def check_kernel_hook_is_honest():
    """A kernel hook that is written but never called must say so, loudly.

    SweepKernelHook exists so that the first Rust kernel on the tick path is a
    call that either happens or does not -- with a counter for each. But the
    hook is not wired yet: the entity AABB field in the real 1.16.5
    VoxelShapeSpliterator is one of eight SRG fields, and guessing it would be
    a reflection read on the hottest path in the game plus a wrong collision.

    That gap is legitimate. What is NOT legitimate is the gap being invisible,
    which is exactly what happened to this project for a week: `native=true`
    next to `117248 sweeps` read as acceleration while nothing was invoked.

    So this check requires three things:
      1. the hook exists and returns -1 (no opinion) rather than a default;
      2. its stats() has a "NEVER FIRED" branch, so an uncalled kernel cannot
         report as a healthy one;
      3. the mixin either CALLS it or SAYS why not in the source.
    """
    root = pathlib.Path(__file__).resolve().parents[2]
    hook = root / "mods/oxihybrid-core/src/main/java/ro/oxihybrid/core/hook/SweepKernelHook.java"
    mixin = root / "mods/oxihybrid-core/src/main/java/ro/oxihybrid/core/mixin/VoxelShapeSweepMixin.java"
    if not hook.exists():
        return "SweepKernelHook.java is missing"
    h = hook.read_text()
    if "NEVER FIRED" not in h:
        return ("SweepKernelHook.stats() has no NEVER FIRED branch -- a kernel "
                "that was never called would report as healthy, which is the "
                "exact lie this project spent a week believing")
    if "return -1" not in h:
        return ("SweepKernelHook.run() does not return -1 for 'no opinion' -- a "
                "default value would be indistinguishable from a result")
    if "poison(" not in h:
        return ("SweepKernelHook has no poison path -- a kernel that loses must "
                "lose once, not on every sweep")
    m = mixin.read_text()
    called = "SweepKernelHook.run(" in m
    explained = "WHY THE KERNEL IS NOT CALLED FROM HERE YET" in m
    if not called and not explained:
        return ("VoxelShapeSweepMixin neither runs SweepKernelHook nor says why "
                "not -- an unwired kernel with no reason is how native=true got "
                "logged for a week")
    return None


def check_cull_kernel_parity():
    """The cull kernel must have a hand-counted answer, not a random one.

    A cull test with random boxes passes by luck: a kernel that returns "all
    visible" is right whenever most boxes are visible. The test that means
    something has known answers on BOTH sides of every plane, and the expected
    count written down as a number a reader can check by hand.

    Three things are required:
      1. NativeCull.selfTest() exists and asserts an exact expected count;
      2. the Java oracle exists in the same shape as the kernel (strict `< 0`
         and `>= 0` on the normal, because that is what entity_cull does -- a
         `> 0` there is a one-bit disagreement on axis-aligned planes);
      3. the mod calls the self-test at shutdown, so a wrong kernel is reported
         and poisoned instead of being quietly trusted.
    """
    root = pathlib.Path(__file__).resolve().parents[2]
    nc = root / "mods/oxihybrid-core/src/main/java/ro/oxihybrid/entity/NativeCull.java"
    ch = root / "mods/oxihybrid-core/src/main/java/ro/oxihybrid/entity/CullHook.java"
    core = root / "mods/oxihybrid-core/src/main/java/ro/oxihybrid/core/OxiHybridCore.java"
    for f in (nc, ch, core):
        if not f.exists():
            return "missing %s" % f.name
    n, c, k = nc.read_text(), ch.read_text(), core.read_text()
    if "selfTest()" not in n:
        return "NativeCull has no selfTest() -- an unexercised kernel is unproven"
    if "expected 5" not in n:
        return ("NativeCull.selfTest() does not assert a hand-counted number -- "
                "a test without a known answer passes by luck")
    if "nx >= 0" not in c:
        return ("CullHook oracle uses `> 0` where the kernel uses `>= 0` -- a "
                "one-bit disagreement on axis-aligned planes that the oracle "
                "would then report as the kernel's fault")
    if "< 0.0D" not in c:
        return ("CullHook oracle does not use strict `< 0` -- vanilla's "
                "Frustum.isVisible culls only on strictly negative, and <= would "
                "cull boxes sitting exactly on the edge")
    if "NativeCull.selfTest()" not in k:
        return ("OxiHybridCore does not run the cull self-test -- a wrong kernel "
                "would be trusted silently")
    if "poison(" not in k:
        return "the self-test failure path does not poison the kernel"
    return None


def check_java_braces_balance():
    """A cut-and-paste that lands between a javadoc and its method breaks the file.

    This happened on 2026-12-13: three helper methods were inserted between the
    javadoc of `mixinConfigState` and `mixinConfigState` itself, so the class was
    closed by a stray brace and the rest of the file sat outside it. javac found
    it (`class, interface, or enum expected`, line 359) -- on the runner, in the
    mod-build step, after a soak had already been dispatched.

    Brace counting without removing comments and strings is useless here, because
    this project's comments contain braces and are longer than the code. So:
    strip block comments, line comments and string literals, then require the
    counts to match AND the final depth to be zero.
    """
    import re as _re
    root = pathlib.Path(__file__).resolve().parents[2]
    core = root / "mods/oxihybrid-core/src/main/java/ro/oxihybrid/core/OxiHybridCore.java"
    if not core.exists():
        return "OxiHybridCore.java is missing"
    t = core.read_text()
    t = _re.sub(r"/\*.*?\*/", "", t, flags=_re.S)
    t = _re.sub(r"//[^\n]*", "", t)
    t = _re.sub(r'"(?:\\.|[^"\\])*"', '""', t)
    depth = 0
    for i, line in enumerate(t.splitlines(), 1):
        depth += line.count("{") - line.count("}")
        if depth < 0:
            return f"OxiHybridCore.java: brace depth goes negative at line {i}"
    if depth != 0:
        return (f"OxiHybridCore.java: brace depth ends at {depth}, not 0 -- a "
                "method is not closed, usually because something was pasted "
                "between a javadoc and the method it documents")
    return None


def check_soak_connects_a_client():
    """`entered=0` from a server nobody joined is not a measurement.

    Every soak until 2026-12-13 printed `packet compress: UNPROVEN ...
    entered=0 seen=0`, and that was read for five dispatches as "the redirect
    did not apply". The redirect may or may not have applied -- the run could
    not tell, because `NettyCompressionEncoder` is loaded when a connection is
    set up and no connection was ever made. The class never loaded, so the mixin
    had nothing to apply to, and the counter honestly reported zero.

    The failure mode this guards is not a missing bot; it is a soak that can say
    `entered=0` and be believed. If soak.sh does not launch a client, the packet
    hook's counters are not evidence and every report built on them is wrong in
    the confident direction.

    Requires: soak.sh invokes loadbot.py, and does it with --play hold so the
    client does not move -- movement changes tick cost and would make the mod
    arm incomparable to the vanilla arm it is measured against.
    """
    root = pathlib.Path(__file__).resolve().parents[2]
    soak = root / "tools/ci/soak.sh"
    if not soak.exists():
        return "soak.sh is missing"
    t = soak.read_text()
    if "loadbot.py" not in t:
        return ("soak.sh never starts a client, so NettyCompressionEncoder is "
                "never loaded and the packet hook's entered=0 proves nothing")
    if "--play hold" not in t:
        return ("soak.sh starts a client without --play hold: a moving client "
                "changes tick cost and the mod arm stops being comparable")
    return None


def check_methods_start_at_class_depth():
    """A brace-balanced file can still have a method declared inside a method.

    This is the failure that survived the brace check. `registerShutdownVerdicts`
    was pasted in the middle of another method's body: the braces summed to zero,
    the file parsed as ONE outer class with a nested method, and javac said
    `illegal start of expression` at a line nobody was looking at -- 169 -- while
    the published tail showed error 359. Seventeen errors followed from the first.

    So: for every top-level method signature, the brace depth BEFORE it must be
    exactly 1 (inside the class, not inside a method). Depth is counted with
    comments and strings removed, the same way as the balance check, because
    this file's comments contain both.

    A method at depth > 1 is not a syntax error in every case -- an anonymous
    class could hold one -- so the check reports the depth rather than refusing
    outright, and names the file and line.
    """
    import re as _re
    root = pathlib.Path(__file__).resolve().parents[2]
    core = root / "mods/oxihybrid-core/src/main/java/ro/oxihybrid/core/OxiHybridCore.java"
    if not core.exists():
        return "OxiHybridCore.java is missing"
    src = core.read_text()
    # Blank out comments and string bodies while KEEPING the newlines, so line
    # numbers still mean what a compiler would say.
    out = []
    i, n = 0, len(src)
    while i < n:
        c = src[i]
        if c == "/" and i + 1 < n and src[i + 1] == "*":
            j = src.find("*/", i + 2)
            j = n if j < 0 else j + 2
            out.append("".join(ch if ch == "\n" else " " for ch in src[i:j]))
            i = j
        elif c == "/" and i + 1 < n and src[i + 1] == "/":
            j = src.find("\n", i)
            j = n if j < 0 else j
            out.append(" " * len(src[i:j]))
            i = j
        elif c == '"':
            j = i + 1
            while j < n:
                if src[j] == "\\":
                    j += 2
                    continue
                if src[j] == '"':
                    j += 1
                    break
                j += 1
            out.append('"')
            out.append("".join(ch if ch == "\n" else " " for ch in src[i + 1:j - 1]))
            out.append('"')
            i = j
        else:
            out.append(c)
            i += 1
    clean = "".join(out)

    depth = 0
    problems = []
    # A top-level member signature: starts at column 4 and ends in "{".
    for num, line in enumerate(clean.splitlines(), 1):
        stripped = line.strip()
        if stripped.endswith("{") and line.startswith("    ") and not line.startswith("     "):
            before = depth
            is_sig = _re.match(
                r"(private|public|protected|static|final|synchronized|void|class)\b",
                stripped)
            if is_sig and before != 1:
                problems.append(
                    f"{num}: '{stripped[:-1].strip()[:48]}' starts at brace depth "
                    f"{before}, not 1 -- it is declared inside another method")
        depth += line.count("{") - line.count("}")
    if problems:
        return "; ".join(problems[:3])
    return None


def check_shutdown_hook_is_registered():
    """A shutdown hook nobody registers prints nothing, and reports no error.

    `registerShutdownVerdicts()` was written during a refactor and then never
    called: the hook that produces every verdict in the file -- compression
    counters, cull self-test, cull call counts, the AABB probe -- was registered
    by nobody. A run would have ended cleanly with zero OxiHybrid lines, and
    nothing anywhere would say why.

    This is the same defect the file already documents for EntityBoxHook
    ("existed for a week with no caller"). Counting call sites is the only check
    that catches it, because a method definition and a method definition with a
    caller look identical in a diff.

    Also required: the verdicts must be written with `emit` (System.out), not
    the logger, because at shutdown the server's logger is closed and both
    LOG.info and the LOG.warning that reports its failure go nowhere. That
    failure was observed: a run ended "oprit curat" and the published log had
    exactly two OxiHybrid lines, neither of them a verdict.
    """
    root = pathlib.Path(__file__).resolve().parents[2]
    core = root / "mods/oxihybrid-core/src/main/java/ro/oxihybrid/core/OxiHybridCore.java"
    if not core.exists():
        return "OxiHybridCore.java is missing"
    t = core.read_text()
    if "registerShutdownVerdicts()" not in t:
        return "the shutdown verdict method does not exist"
    if t.count("registerShutdownVerdicts()") < 2:
        return ("registerShutdownVerdicts() is defined but never called -- the "
                "hook that prints every verdict is registered by nobody")
    if "private static void emit(" not in t:
        return ("there is no emit(): verdicts written with LOG.* at shutdown go "
                "nowhere, because the server closes its logger first")
    hook = t[t.find("registerShutdownVerdicts() {"):]
    if "emit(" not in hook:
        return "the shutdown hook does not use emit()"
    return None


def check_soak_publishes_full_log():
    """A log copied and then truncated is a log that never existed.

    soak-smoke.yml copied /tmp/mod-full.txt to .live/soak-mod-arm.txt and then,
    four lines later, reopened the same path with `> ` and wrote `tail -70`
    into it. The copy was destroyed before anything read it -- every run. That
    is why the shutdown block was absent from every published artifact even
    after the SIGTERM fix made it exist.

    Two conditions: the arm file is written with `cat`, and the verdict lines
    are also pulled out by name into a file of their own.
    """
    root = pathlib.Path(__file__).resolve().parents[2]
    wf = root / ".github/workflows/soak-smoke.yml"
    if not wf.exists():
        return "soak-smoke.yml is missing"
    t = wf.read_text()
    if "git checkout -q -B soak-results-push FETCH_HEAD" in t and "cp -a .live/." not in t:
        return ("the publish step checks out soak-results (which overwrites "
                ".live/) without stashing this run's files first -- the "
                "checkout replaces the freshly written log with the last "
                "published one, and the commit then publishes stale data")
    if "# bratul mod, START=" not in t:
        return ("the published header has no START= timestamp, so a stale file "
                "cannot be told apart from a fresh one (the old header printed "
                "the publish time, which made stale logs look current)")
    if "cat /tmp/mod-full.txt" not in t:
        return ("the mod arm is published without `cat` -- if it is a tail, the "
                "shutdown block (cull verdict, self-test, AABB probe) is not in "
                "the artifact")
    if "tail -70 /tmp/mod-full.txt" in t:
        return ("soak-smoke.yml still writes `tail -70` of the mod log into the "
                "published file, which is the truncation that lost the verdict")
    if ".live/soak-verdicts.txt" not in t:
        return ("the OxiHybrid verdict lines are not pulled into their own "
                "file; grepping by name is what survives a truncation")
    return None


def check_soak_stops_gracefully():
    """A soak that SIGKILLs the server never runs its shutdown hook.

    The mod prints every verdict -- whether the cull kernel ran, whether its
    self-test passed, which field holds the AABB -- from a Runtime shutdown
    hook. `kill -9` does not run shutdown hooks. A week of soak runs collected
    eight fine samples and then discarded the one block that said whether the
    native path was alive, and the log looked complete because sampling had
    worked.

    Two conditions: a TERM must come before any KILL, and the verdict lines
    must be pulled into the published output by name rather than hoped for in a
    tail.
    """
    root = pathlib.Path(__file__).resolve().parents[2]
    sh = root / "tools/ci/soak.sh"
    if not sh.exists():
        return "tools/ci/soak.sh is missing"
    # Comments are removed first. The prose above the fix quotes "kill -9" to
    # explain why it was wrong, and a check that cannot tell a comment from a
    # command would fail on its own documentation -- which is how a real check
    # gets switched off.
    t = "\n".join(line.split("#", 1)[0] for line in sh.read_text().splitlines())
    term = t.find('kill -TERM')
    kill9 = t.find('kill -9')
    if term < 0:
        return ("soak.sh never sends SIGTERM, so the mod's shutdown hook never "
                "runs and every verdict it prints is lost")
    if 0 <= kill9 < term:
        return ("soak.sh sends SIGKILL before SIGTERM, which is the same as "
                "never sending SIGTERM: shutdown hooks do not run")
    if 'OxiHybrid backend:' not in t:
        return ("soak.sh does not check whether the mod loaded at all before "
                "reporting kernel verdicts -- 'kernel never fired' and 'the jar "
                "was in mods/ and nobody loaded it' are different failures")
    if 'OxiHybrid (hook|probe|granita)' not in t:
        return ("soak.sh does not pull the OxiHybrid verdict lines into the "
                "published output by name -- a tail of 60 lines will not "
                "contain them")
    return None


def check_gc_arm_exists():
    """The 'make GC invisible' claim needs a collector that can back it."""
    root = pathlib.Path(__file__).resolve().parents[2]
    sh = root / "tools/ci/soak.sh"
    flags = root / "tools/ci/jvm_flags.sh"
    for f in (sh, flags):
        if not f.exists():
            return "missing %s" % f.name
    s, fl = sh.read_text(), flags.read_text()
    if "SOAK_GC" not in s:
        return "soak.sh has no SOAK_GC -- the collector cannot be A/B'd"
    if "Shenandoah" not in fl:
        return ("jvm_flags.sh has no Shenandoah set -- on JDK 11 it is the only "
                "concurrent collector with low pauses; ZGC needs 15+")
    if "UseShenandoahGC" not in s:
        return "soak.sh has no gcgone arm using Shenandoah"
    if "MaxGCPauseMillis" in s.split("gcgone)")[1].split(";;")[0]:
        return ("the gcgone arm passes MaxGCPauseMillis, which Shenandoah "
                "ignores -- a flag that is silently ignored in a receipt is a "
                "lie the receipt tells")
    return None


def main() -> int:
    # The hook and net classes also import our own Minecraft-free classes
    # (NativeLibrary, NativeProbe, NativePerf, the jni bindings). build_mod.sh
    # compiles those in its FIRST javac pass and puts them on the second one's
    # classpath; this checker has a single pass, so they join `sources` here.
    # Without them javac answers "package ro.oxihybrid.jni does not exist" and
    # "cannot find symbol: NativeLibrary" -- run 50514920595, 8 diagnostics.
    own = (ROOT / "mods/oxihybrid-core/src/main/java/ro/oxihybrid")
    sources = (sorted(MIXIN_DIR.glob("*.java"))
               + sorted(HOOK_DIR.glob("*.java"))
               + sorted(NET_DIR.glob("*.java"))
               + [own / "core/NativeLibrary.java",
                  own / "core/NativePerf.java",
                  own / "core/NativeProbe.java",
                  own / "core/backend/Backend.java",
                  own / "core/backend/BackendSelector.java"]
               + sorted((own / "jni").glob("*.java"))
               + sorted((own / "core" / "light").glob("*.java"))
               + sorted((own / "core" / "nav").glob("*.java"))
               + sorted((own / "core" / "redstone").glob("*.java"))
               + sorted((own / "light").glob("*.java"))
               + sorted((own / "entity").glob("*.java"))
               + sorted((own / "longmap").glob("*.java"))
               + sorted((own / "palette").glob("*.java"))
               + sorted((own / "parity").glob("*.java"))
               + sorted((own / "tracker").glob("*.java")))
    ok(bool(sources), f"{len(sources)} source file(s) to compile")

    work = pathlib.Path(tempfile.mkdtemp(prefix="mixincheck-"))
    try:
        stub_src = work / "stubs"
        for rel, body in STUBS.items():
            f = stub_src / rel
            f.parent.mkdir(parents=True, exist_ok=True)
            f.write_text(body, encoding="utf-8")

        # The hook imports the real NativeLibrary, which needs no Minecraft.
        mod_src = ROOT / "mods/oxihybrid-core/src/main/java"
        classpath = []

        # The config must name every class that exists and nothing that does not.
        cfg = json.loads(CONFIG.read_text(encoding="utf-8"))
        named = cfg.get("mixins", []) + cfg.get("client", []) + cfg.get("server", [])
        present = {p.stem for p in MIXIN_DIR.glob("*.java")}
        # A CLASS ON DISK THAT THE CONFIG DOES NOT NAME IS ALLOWED ONLY IF IT
        # SAYS WHY, IN ITS OWN SOURCE.
        # -----------------------------------------------------------------
        # The old rule was exact equality, which meant a mixin could be either
        # loaded or deleted -- no way to keep a file for its compile-time check
        # while leaving it out of the transformer. PlayerTrackingSetMixin is
        # exactly that: it never applied, no row in HOTSPOTS.csv names its
        # class, and a third guess at a field name would be the third guess.
        #
        # So the exception is a written one. A mixin absent from the config must
        # have NOT IN THE CONFIG in its first sixty lines, or this fails. That is
        # the same shape as unwired-native.txt: a debt register, not a slip.
        excluded = {}
        for stem in present - set(named):
            src = MIXIN_DIR / f"{stem}.java"
            head = src.read_text(encoding="utf-8")[:4000]
            if "NOT IN THE CONFIG" not in head:
                excluded[stem] = "no reason in the source"
        ok(not excluded,
           f"every mixin off the config says why ({sorted(excluded)})" if excluded
           else f"mixins.json names every class on disk, or the class says why not "
                f"(excluded: {sorted(present - set(named))})")
        missing = sorted(set(named) - present)
        ok(not missing, f"every mixin the config names exists on disk ({missing})")
        ok(cfg.get("package") == "ro.oxihybrid.core.mixin",
           "mixins.json package is ro.oxihybrid.core.mixin")
        # defaultRequire 0 ON PURPOSE, AND THIS CHECK LEARNED IT LATE.
        # ---------------------------------------------------------
        # It asserted == 1 for a week. The config was changed to 0 with the
        # reason written in it -- an injection point that does not match must be
        # skipped, not fatal, because a server that boots without the hook is
        # the requirement and a server that refuses to boot is not. The checker
        # kept failing the correct file, which makes a checker that people learn
        # to ignore.
        # 1, NOT 0 -- AND THE CHECK HAD IT BACKWARDS.
        # ----------------------------------------
        # It asserted `== 0` with a comment saying a hook that cannot attach
        # should be skipped rather than fatal. That reasoning is right about
        # the INDIVIDUAL injectors and wrong about the DEFAULT.
        #
        # `defaultRequire` is the floor for every injector that does not state
        # its own. At 0, a mixin whose method name silently stopped matching
        # would be skipped and the server would log nothing -- which is exactly
        # the failure this project spent a week on (`reached=0` while the log
        # said the native path was active). At 1, a rename is a load-time error
        # that names itself.
        #
        # The three injectors that must tolerate a mapping difference -- the
        # Lithium ports -- declare `require = 0` on themselves, where the
        # tolerance is a decision with a reason next to it. The default is 1.
        ok(cfg.get("injectors", {}).get("defaultRequire") == 1,
           "defaultRequire is 1: an injector that stops matching fails loudly; "
           "the three with require=0 opt out individually")

        # THE CONFIG MUST NAME A REFMAP, AND THIS CHECK USED TO DEMAND THE
        # OPPOSITE.
        # --------------------------------------------------------------
        # The old reasoning was: a refmap comes from the Mixin annotation
        # processor inside a ForgeGradle build, this project has a bare javac,
        # so `"refmap": false` is the honest setting and names resolve
        # literally against the obfuscated server jar.
        #
        # Two boots disproved the last clause. Arclight is a Forge hybrid: the
        # class Mixin transforms does not answer to every SRG name the way an
        # obfuscated vanilla jar would, and on run 48950214284 the map that WAS
        # loaded changed nothing because the name never existed in the class to
        # begin with.
        #
        # So the check inverts. A config that names no refmap now fails, because
        # a mixin that cannot resolve its target is a hook that silently does
        # nothing, and that failure mode has already cost this project two
        # weeks. `bench/mixin/gen_refmap.py` generates the file and switches the
        # config in one step; `--check` keeps them from drifting.
        refmap = cfg.get("refmap")
        named = isinstance(refmap, str) and refmap.endswith(".json")
        present = named and (CONFIG.parent / refmap).is_file()
        ok(named,
           "mixins.json names a refmap (names cannot resolve literally on Arclight)")
        ok(present,
           f"the refmap it names exists in resources ({refmap!r})")

        # mods.toml must point at the config, at TOP LEVEL. This was wrong once:
        # the key was appended at the end of the file, which put it inside the
        # last [[dependencies]] table, where Forge never reads it.
        #
        # Parsed, not string-matched. The first version of this check split the
        # text on "[[" and searched the part before it -- and a COMMENT two
        # lines above the key contains "[[dependencies.oxihybridcore]]", so the
        # split cut the file in a place that hid the key and the check failed on
        # a correct file. A parser cannot be fooled by a comment; a substring
        # search can, in both directions.
        # THE CONFIG IS NAMED IN THE MANIFEST, NOT IN mods.toml.
        # ------------------------------------------------
        # On Forge 1.16.5 the ModLauncher mixin service reads the jar
        # manifest's `MixinConfigs` attribute. A `mixins=` key in mods.toml is
        # read by a different loader generation and does nothing here -- it sat
        # in this repo for a week while two of five mixins never existed as far
        # as the launcher was concerned.
        #
        # This check required that key and therefore demanded the thing that
        # does not work. It now requires what the loader actually reads, and it
        # reads it from the build script that writes it -- the same source
        # bench/verify_mod_structure.py uses, so the two cannot disagree.
        import re as _re
        build_script = (pathlib.Path(__file__).resolve().parent.parent.parent
                        / "tools" / "ci" / "build_mod.sh")
        named = []
        if build_script.is_file():
            named = _re.findall(
                r'echo "MixinConfigs:\s*([^"]+)"',
                build_script.read_text(encoding="utf-8"))
        ok(bool(named),
           "build_mod.sh writes a MixinConfigs manifest attribute")
        if named:
            ok(CONFIG.is_file() and CONFIG.name == named[0].strip(),
               f"the config the manifest names exists in resources ({CONFIG.name})")

        # File questions first, so the BLOCKED branch below cannot swallow them.
        kh = check_kernel_hook_is_honest()
        ok(kh is None, "the first kernel hook is honest about whether it ran" if kh is None else kh)

        # EVERY IMPORT A MIXIN MAKES MUST HAVE A STUB, LOCALLY TOO.
        # ------------------------------------------------
        # This check already existed and ran only in the build workflow, so the
        # one place it should have been consulted first -- before a soak was
        # dispatched -- was the one place it was not. A missing stub for
        # NettyCompressionEncoder made build_mod.sh fail, the mod arm ran the
        # PREVIOUS jar, and the published numbers were for code that had not
        # changed. Running it locally costs milliseconds.
        stub_problems = check_every_import_has_a_stub()
        ok(not stub_problems,
           "every mixin import has a compile stub" if not stub_problems
           else "; ".join(stub_problems[:3]))

        soak_bot = check_soak_connects_a_client()
        ok(soak_bot is None,
           "the soak connects a client, so the packet counters mean something"
           if soak_bot is None else soak_bot)

        method_depth = check_methods_start_at_class_depth()
        ok(method_depth is None,
           "every top-level method starts at class depth" if method_depth is None
           else method_depth)

        # THE JAR MUST RUN ON JDK 8 THROUGH 17. The plugins span that range,
        # and `--release 8` only fails this at compile time, seven minutes in.
        # The check is already written; it just was not called from here, which
        # is the same defect as every other one in this file: a check nobody
        # consults is a check that does not exist.
        import subprocess as _sp
        _root = pathlib.Path(__file__).resolve().parents[2]
        _j8 = _sp.run(["python3", str(_root / "tools/ci/check_java8_api.py")],
                      capture_output=True, text=True)
        ok(_j8.returncode == 0,
           "no Java 9+ API or syntax in a --release 8 tree"
           if _j8.returncode == 0
           else _j8.stdout.strip().splitlines()[0][:160])

        sane = check_java_looks_sane()
        ok(not sane,
           "every mod source is structurally whole and not cut short"
           if not sane else "; ".join(sane[:3]))

        obf = check_no_direct_field_access_on_obfuscated_types()
        ok(not obf,
           "no mixin reads an obfuscated member directly (accessors only)"
           if not obf else "; ".join(obf[:3]))

        jar_mixin = check_every_jar_build_has_mixin_annotations()
        ok(not jar_mixin,
           "every workflow that builds the jar fetches and sets the Mixin annotations"
           if not jar_mixin else "; ".join(jar_mixin[:3]))

        alloc = check_every_kernel_proves_no_allocation()
        ok(not alloc,
           "every tick-path kernel proves it does not allocate"
           if not alloc else "; ".join(alloc[:3]))

        fin = check_final_locals_assigned_once()
        ok(not fin,
           "no final local is assigned in both a try and its catch"
           if not fin else "; ".join(fin[:3]))

        twice = check_counters_increment_once_per_method()
        ok(not twice,
           "every counter is incremented once per method, and entered= is guarded"
           if not twice else "; ".join(twice[:3]))

        clean = check_build_starts_from_an_empty_work_dir()
        ok(not clean,
           "the build starts from an empty work directory (same sources => same jar)"
           if not clean else "; ".join(clean[:3]))

        order = check_our_jar_enters_the_lineup_before_the_mod_arm()
        ok(not order,
           "our jar is in the lineup before the mod arm runs"
           if not order else "; ".join(order))

        phys = check_mixin_status_is_physical()
        ok(not phys,
           "mixin status is read from the target class, not from a config list"
           if not phys else "; ".join(phys[:3]))

        cfg = check_mixin_config_is_declared_twice()
        ok(not cfg,
           "the mixin config is named in mods.toml and in the jar manifest"
           if not cfg else "; ".join(cfg[:3]))

        mc = check_no_minecraft_types_outside_mixin()
        ok(not mc,
           "the decision layer names no Minecraft type (it compiles without stubs)"
           if not mc else "; ".join(mc[:3]))

        shadows = check_shadowed_fields_are_used()
        ok(not shadows,
           "every @Shadow field is read, not just declared"
           if not shadows else "; ".join(shadows[:3]))

        claims = check_no_unmeasured_claims()
        ok(claims is None,
           "the level summary does not claim more than its counters show"
           if claims is None else claims)

        desc = check_deflate_descriptor()
        ok(not desc, "the deflate redirect targets the 1.16.5 overload"
           if not desc else "; ".join(desc))

        braces = check_java_braces_balance()
        ok(braces is None, "OxiHybridCore.java is brace-balanced" if braces is None else braces)

        hook = check_shutdown_hook_is_registered()
        ok(hook is None, "the shutdown hook is registered and its verdicts survive"
           if hook is None else hook)

        fulllog = check_soak_publishes_full_log()
        ok(fulllog is None, "the soak publishes the full log, verdicts by name"
           if fulllog is None else fulllog)

        graceful = check_soak_stops_gracefully()
        ok(graceful is None, "the soak stops gracefully, so verdicts survive"
           if graceful is None else graceful)

        cull = check_cull_kernel_parity()
        ok(cull is None, "the cull kernel has a hand-checked oracle" if cull is None else cull)

        gcarm = check_gc_arm_exists()
        ok(gcarm is None, "there is a collector arm that can make GC disappear" if gcarm is None else gcarm)

        soak = check_soak_has_two_arms()
        ok(soak is None,
           "soak-ul are doua brate si poate zice 'mai usor ca vanilla'" if soak is None
           else soak)

        counters = check_compress_counters()
        ok(not counters,
           "PacketCompressHook counts entries (" + ", ".join(counters) + ")"
           if counters else
           "PacketCompressHook counts entries and names its first refusal")

        # Only compilation needs a compiler. Everything above answers a
        # question about files, and the BLOCKED branch below must not take
        # those answers down with it.
        javac = shutil.which("javac")
        if not javac:
            # No JDK here. That is BLOCKED, not PASS, and the message says which
            # check is missing rather than pretending the source is fine.
            print("  BLOCKED javac is not in PATH; source not compiled")
            print(f"\n{checks} checks, {len(fails)} failed, 1 blocked")
            return 2

        out = work / "classes"
        out.mkdir()
        stub_files = [str(p) for p in stub_src.rglob("*.java")]
        r = subprocess.run(
            [javac, "--release", "8", "-nowarn", "-d", str(out)]
            + stub_files + [str(s) for s in sources],
            capture_output=True, text=True,
        )
        ok(r.returncode == 0, "mixin and hook compile against the 1.16.5 stubs")
        if r.returncode != 0:
            print("    " + (r.stderr or r.stdout).strip().replace("\n", "\n    ")[:2000])

    finally:
        if "--keep" in sys.argv:
            print(f"  kept {work}")
        else:
            shutil.rmtree(work, ignore_errors=True)


    for f in fails:
        print(f"  FAIL {f}")
    return 1 if fails else 0


if __name__ == "__main__":
    raise SystemExit(main())
