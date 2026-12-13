<h1 align="center">Tyflow - Event-Driven Particle Simulation Toolkit for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-4c9a2a?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0a65c2?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-ffa500?style=flat" alt="Version 2026.1"></p>

<p align="center"><i>Tyflow - particle simulation, birth events, collision operators, flow caching</i></p>

<p align="center"><img src="./assets/cover.png" alt="Tyflow on Windows, reference page banner" width="100%"></p>

<h2 align="center">💾 Download for Windows 10/11</h2>

<p align="center">
  <a href="https://kavyaworks12.github.io/tyflow/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Tyflow

Tyflow is a node-based particle and simulation toolkit by Tyson Ibele for Windows desktop 3D applications. It builds event-driven flows with birth, death, collision, and meshing operators for VFX and motion graphics work.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit | Windows 11 64-bit |
| CPU | Quad-core 2.5 GHz | 8-core 3.5 GHz or higher |
| RAM | 8 GB | 32 GB |
| GPU | DirectX 11 compatible | DirectX 12, 8 GB VRAM |
| Storage | 2 GB free space | SSD with 20 GB for caches |
| Host app | 3ds Max 2018 | 3ds Max 2023 or newer |

## Recipes

### Recipe 1: Emit particles from a mesh surface
​
Build a basic surface emitter that releases particles across a sampled object.

1. Add a TyFlow object from the Create panel and open the Tyflow editor.
2. Add a Birth Surface operator and pick your source mesh with the Pick Node button.
3. Set Birth Count and adjust the Spread value to control initial distribution.
4. Add a Position Surface operator if you need to re-seed points after birth.

**Gotcha:** Birth Surface samples the mesh at the frame it is evaluated, so animated source geometry changes emission each frame unless you freeze it.

### Recipe 2: Trigger a birth event on particle collision

Make particles spawn a second generation when they hit a deflector.

1. Create a Collision test and wire it to a Deflector operator in the same event.
2. Add a new event and connect it from the Collision test output.
3. Inside the new event, place a Birth Event operator to generate child particles.
4. Set the birth count per parent and optionally inherit velocity from the parent.

**Gotcha:** Collision tests only fire once per particle per event unless you add a Send Out or re-entry path, so a particle resting on a surface will not keep spawning.

### Recipe 3: Cache a simulation to disk

Bake your flow to cache files so playback no longer re-simulates.

1. Add a TyCache operator to the event that owns your final particle state.
2. Set the cache file path and pick a format such as TYC or PRT.
3. Choose the frame range and press the Export or Cache button.
4. Scrub the timeline to confirm playback reads from disk rather than live simulation.

**Gotcha:** Cached files store particle counts per frame, so extending the timeline past the last cached frame will resume live simulation and can produce a jump.

### Recipe 4: Mesh particles into a surface

Convert a particle cloud into a watertight mesh for rendering.

1. Add a TyMesher operator after your particle event and wire the event into it.
2. Set the meshing method to Particle Meta Mesh or Volume.
3. Tune the Radius and Iso Value until surfaces merge cleanly.
4. Enable Relax or Smooth passes to reduce faceting on the output.

**Gotcha:** Meta mesh radius is world-space, so scaling the TyFlow object changes the apparent thickness of the surface.

### Recipe 5: Kill particles on a condition

Remove particles that leave a volume or exceed a speed limit.

1. Add a Speed test and set the threshold to the value you want to enforce.
2. Wire the Speed test output to a new event containing a Delete operator.
3. Alternatively, use a Volume test with a picked mesh to cull particles outside bounds.
4. Set the test to Invert if you want to keep particles inside the volume instead.

**Gotcha:** Delete removes particles at the end of the event evaluation, so operators later in the same event still process them that frame.

### Recipe 6: Export particles as Alembic

Hand off simulated particles to another DCC application.

1. Add a TyCache operator and set the format to Alembic.
2. Choose whether to export particles only or include the meshed surface.
3. Set the frame range and press the Export button.
4. Load the resulting ABC file in your target application and verify the frame count.

**Gotcha:** Alembic does not carry velocity channels by default, so motion blur in the receiving application will need to be re-derived from position data.

## FAQ
​
### How do events pass particles between each other?

Events are connected by tests and operators that send particles along the flow. A test such as Collision or Speed outputs to the next event when its condition is met, otherwise particles continue or are deleted.

### Can I run multiple TyFlow objects in one scene?

Yes. Each TyFlow object owns its own flow and cache, and they can reference each other through operators like Birth Flow or Collision with a mapped object.

### What file formats can TyCache write?

TYC, PRT, and Alembic are the common formats. TYC is the native binary cache, PRT suits interchange with other particle tools, and Alembic is best for handoff to other DCC packages.

### Does Tyflow support retiming a cached simulation?

Cached playback follows the host timeline. You can shift the cache start frame or play it back at a different speed, but the underlying simulation is not resampled.

## Notes

Tyflow is developed by Tyson Ibele and runs as a plugin inside Autodesk 3ds Max. Autodesk and 3ds Max are trademarks of Autodesk, Inc. Feature names and operator labels referenced here follow the current Tyflow release notes.

<!-- m:c04c87d266 -->
