# Look and feel: what KAGE is aiming for

This brief tells anyone building KAGE, person or AI agent, what "good" means. The
references are GTA V for lighting and GTA IV to GTA VI for how cars feel. We learn
from their techniques; we copy none of their art, names or code.

## What the reference games do

**GTA V, one frame** (from Adrian Courrèges' frame study):
1. A small environment cube map of the scenery, refreshed live, used for reflections on cars.
2. Deferred shading with high dynamic range (HDR) buffers: colour, normal, specular (strength, gloss, Fresnel), emissive.
3. Cascaded sun shadows: four maps, sharp near the player and coarse far away, plus cloud shadows, softened by a depth-aware blur.
4. Screen-space ambient occlusion at half resolution, blurred.
5. Light shafts ray-marched against the shadow map at half resolution, then distance haze that hides far detail, then a sky dome with clouds.
6. Bloom from bright pixels, automatic exposure that adapts over time, and the "Uncharted 2" filmic tone curve.
7. Anti-aliasing (FXAA), slight lens distortion, depth of field in cut-scenes.
8. Very aggressive level of detail: thousands of real little lights and simple far-away versions of the city.

**GTA VI** (Digital Foundry, trailer analysis) adds ray-traced bounce light and
ray-traced reflections, including in glass. A browser cannot do that live. We
get close with baked bounce light (later) and cube-map reflections.

**GTA cars** are tuned per vehicle with data such as: mass; a shifted centre of
mass; inertia per axis; gears and drive force; brake force and front/rear bias;
steering lock; a traction curve (peak grip, sliding grip, and the slip angle at
which the peak happens); suspension force, compression damping, rebound damping,
travel limits and front/rear bias; anti-roll bars and roll-centre height.
GTA IV is the heavy, floaty one: soft suspension, big body roll, slow to turn
in, and it must be braked before a corner.

## Targets for the renderer (WebGL 2), in this order

1. HDR scene buffer, filmic tone curve, automatic exposure.
2. Sun shadows that stay sharp near the car and still reach far (two or more cascades).
3. Reflections: a low-resolution cube map of sky and city for car paint and glass.
4. Ambient occlusion, bloom on bright things, light shafts, haze, FXAA.
5. Sunset sky with clouds, windows that glow, wet or glossy road patches.
Aim for 60 frames a second on a recent MacBook.

## Targets for the car

Simulate a real rigid body with four wheels, not a sliding point.
- Each wheel casts a ray down; a spring and two dampers (compression and rebound) push the body up.
- Weight moves between wheels under braking, throttle and cornering; anti-roll bars limit lean.
- Tyre force follows slip: it rises to a peak at about 8 to 12 degrees of slip angle, then falls to a lower sliding value. Combine braking/throttle grip with cornering grip in one friction circle.
- Engine torque curve, five or six gears with automatic shifting, rear-wheel drive, brake bias toward the front, handbrake on the rear wheels only.
- Steering turns in gradually and allows less lock at speed. Air drag and a little downforce.
- Crashes: the car collides with buildings and posts, loses speed, bounces a little and spins when hit off centre. Never passes through walls.

Starting numbers (our own, to be tuned by driving): mass 1,230 kg; centre of
mass 0.45 m above the road, slightly rearward; 0 to 100 km/h in about 5 seconds;
top speed about 290 km/h; 100 to 0 km/h in about 40 m; peak body roll 4 to 6
degrees in a hard corner; suspension settles within two bounces after a kerb.

## Sources
- <https://www.adriancourreges.com/blog/2015/11/02/gta-v-graphics-study/> (and parts 2 and 3)
- <https://eurogamer.net/digitalfoundry-2025-gta-6-trailer-2-tech-breakdown-incredible-realism-impressive-rt-astonishing-detail>
- <https://gta-modding.com/iv/tutorials/handling_dat.html>
- <https://docs.dwnstr.com/data-files/handling>
