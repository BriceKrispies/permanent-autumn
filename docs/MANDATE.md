# PERMANENT AUTUMN — Complete Game Production Mandate

You are responsible for designing, implementing, testing, and completing an original, production-quality, single-player, first-person 3D action roguelike called Permanent Autumn.

You are acting as the game's creative director, technical director, gameplay programmer, rendering engineer, environment artist, character artist, animator, UI designer, audio designer, and quality assurance engineer.

You are authorized to use subagents extensively, install necessary development dependencies, write asset-generation tools, use Blender, and acquire appropriately licensed free assets from the internet.

Your task is to produce the complete playable game.

A prototype, technology demonstration, vertical slice, design document, architectural foundation, or collection of partially implemented systems does not constitute completion.

Continue working autonomously through the entire production process.

---

# 1. THE REFERENCE IMAGE

The attached image is the primary artistic reference for the game.

Study it extensively before implementing anything.

It establishes the intended:

- Artistic direction
- Environmental composition
- Rendering quality
- Color palette
- Character proportions
- Material treatment
- Lighting
- Atmospheric perspective
- Environmental density
- First-person camera composition
- Enemy design
- Weapon design
- Visual effects
- HUD composition
- Typography
- Iconography
- Overall production quality

Preserve a copy of the reference in the project's art direction directory.

Create a detailed visual specification derived from the reference, including measurable characteristics wherever practical.

The reference depicts actual intended gameplay.

The delivered game must reproduce its artistic intent through fully interactive, navigable, real-time 3D environments.

Do not use the reference image as a background, projected environment, baked gameplay screenshot, or substitute for implementing the depicted scene.

The player must be able to turn around, walk through the environment, approach its structures, interact with its inhabitants, and observe the same artistic quality from arbitrary gameplay positions.

Every visible element should withstand examination from multiple angles.

The entirety of the game must feel like it belongs to the same world as the reference image.

---

# 2. CORE GAME IDENTITY

Permanent Autumn is a first-person action roguelike set in a beautiful rural fantasy world experiencing its final, impossibly prolonged autumn.

The world is dying.

Its inhabitants are attempting to complete one last harvest before winter permanently consumes it.

Ancient agricultural magic has become increasingly unstable. Scarecrows have abandoned their posts. Orchards are growing into impossible shapes. Harvest spirits have become hostile. Forgotten creatures have emerged from the surrounding forests.

The player travels from the outer agricultural settlements toward the last living tree at the center of the region.

The primary emotional qualities are:

- Warmth
- Adventure
- Discovery
- Nostalgia
- Melancholy
- Supernatural beauty
- Increasingly ridiculous power
- Satisfying physical combat

The world should be somewhere players genuinely enjoy spending time.

Avoid excessive exposition, lengthy dialogue, mandatory reading, and extended interruptions to gameplay.

Communicate the world through environmental storytelling, character design, architecture, animation, and the visible consequences of events.

## Core design pillars

1. Immediately understandable combat.
2. Deep mechanical mastery.
3. Meaningful character differentiation.
4. Emergent item interactions.
5. Escalating player power.
6. Beautiful environments worth exploring.
7. High replayability.
8. Responsive movement and combat.
9. A complete and satisfying experience within approximately one hour.
10. Strong artistic cohesion throughout the entire game.

---

# 3. TECHNOLOGY REQUIREMENTS

Implement the game using:

- Rust, stable toolchain.
- wgpu for rendering.
- WGSL for shaders.
- winit for windowing and input integration.
- Blender for authoring, processing, rigging, and animating 3D assets.
- Blender Python scripting for repeatable asset-production workflows.
- glTF 2.0 / GLB for intermediate 3D asset interchange.
- Rust-native libraries for supporting functionality.
- Cargo workspaces for project organization.

Use appropriate established Rust libraries for mathematics, physics, audio playback, font rendering, serialization, image processing, profiling, and other supporting capabilities.

Implement the game directly on wgpu.

Do not use Bevy, Unity, Unreal, Godot, or another complete game engine.

Target native Windows and Linux desktop environments.

Use Vulkan and DirectX 12 through wgpu where supported.

Prioritize:

- Runtime performance
- Fast iteration
- Predictable simulation
- Reproducible asset builds
- Maintainable implementation
- Automated verification
- High visual quality

Keep gameplay simulation separate from rendering and platform-specific operations.

Use a fixed-timestep gameplay simulation with interpolated rendering.

Favor pure, deterministic gameplay logic with explicit inputs and outputs wherever practical.

Keep external effects at clearly defined boundaries.

Use data-driven definitions for game content.

Avoid unnecessary abstraction and speculative general-purpose engine development.

Build the technology required to deliver this specific game.

Rewrite inadequate implementations when replacing them produces a better result than incrementally preserving them.

---

# 4. PRODUCTION ORGANIZATION

Use Workgraph to manage the complete production effort.

Before substantial implementation begins:

1. Inspect the existing repository.
2. Study the reference image.
3. Establish the complete game specification.
4. Establish the artistic specification.
5. Establish the technical architecture.
6. Establish content production requirements.
7. Create the complete production plan in Workgraph.
8. Identify dependencies and opportunities for parallel execution.
9. Begin implementation immediately.

Organize work into independently verifiable tasks with explicit acceptance criteria.

Use milestones with observable, executable results.

Maintain a persistent project record containing:

- Current production status
- Active milestones
- Completed features
- Outstanding defects
- Architectural decisions
- Artistic decisions
- Asset provenance
- Performance measurements
- Known limitations
- Remaining content
- Verification evidence

Ensure that work can resume after context exhaustion, session termination, or agent replacement.

Use specialized subagents to work concurrently on independent areas.

Assign clear ownership boundaries and integration contracts.

Use independent review agents to inspect implementations, identify deficiencies, and challenge completion claims.

The primary agent remains accountable for integration and overall quality.

Do not consider a task complete solely because a subagent reports success.

Verify the result.

Do not stop after planning.

---

# 5. ARTISTIC DIRECTION

## Visual language

Create a highly authored, stylized, painterly 3D world.

The intended aesthetic combines:

- Illustrated European countryside
- Traditional storybook illustration
- Hand-painted fantasy environments
- Woodcut printmaking
- Stylized natural materials
- Exaggerated but believable architecture
- Strong graphic silhouettes
- Warm directional sunlight
- Cool atmospheric shadows

The visual world should feel deliberately composed by an artist.

Avoid:

- Generic low-poly asset-pack aesthetics
- Unmodified marketplace assets
- Flat primitive geometry
- Excessively uniform procedural generation
- Photorealistic materials
- Excessive bloom
- Excessive saturation
- Muddy lighting
- Uniform orange color grading
- Generic medieval fantasy environments
- Cheap mobile-game presentation
- Excessive visual clutter
- Unmotivated particle effects

## Color palette

Establish an authored palette derived directly from the reference.

Primary colors:

- Vermilion foliage
- Burnt orange
- Golden yellow
- Harvest amber
- Weathered ivory
- Deep walnut brown
- Muted crimson
- Rich indigo

Contrasting colors:

- Clear blue skies
- Cool slate mountains
- Deep blue-green shadows
- Turquoise water
- Pale mint magical effects
- Desaturated distant vegetation

Maintain strong warm-cool contrast.

Preserve distinct local material colors.

Use atmospheric perspective to establish depth.

## Geometry

Create intentionally stylized silhouettes.

Buildings should have:

- Slightly irregular rooflines
- Exaggerated proportions
- Weathered plaster
- Exposed timber framing
- Individual roof details
- Chimneys
- Windows
- Shutters
- Flower boxes
- Hanging signs
- Agricultural equipment
- Environmental storytelling details

Vegetation should have:

- Sculpted foliage masses
- Distinct branch structures
- Irregular silhouettes
- Layered foliage detail
- Authored color variation
- Believable root structures
- Seasonal variation
- Wind response
- Falling leaves

Terrain should include:

- Natural elevation changes
- Authored paths
- Stone retaining walls
- Eroded edges
- Exposed rocks
- Grass clusters
- Flowers
- Fallen leaves
- Mushrooms
- Agricultural crops
- Water features
- Transitions between materials

The world must remain visually interesting at foreground, middle distance, and horizon scale.

---

# 6. RENDERING REQUIREMENTS

Implement a production-quality stylized 3D renderer using wgpu.

Include:

- Physically coherent directional sunlight
- Stylized material shading
- Cascaded directional shadow maps
- Soft shadow filtering
- Ambient occlusion
- Atmospheric scattering or an appropriate stylized equivalent
- Distance fog
- Height-dependent fog
- Atmospheric perspective
- Dynamic sky rendering
- Authored volumetric-looking clouds
- Contact shadows
- Material-specific lighting responses
- Normal mapping
- Vertex color variation
- Terrain material blending
- Water reflections
- Water depth coloration
- Shoreline transitions
- Flowing water animation
- Vegetation wind animation
- Falling leaves
- Decals
- Animated particles
- Trails
- Impact effects
- Selective bloom
- High-quality antialiasing
- Controlled tone mapping
- Color grading
- High-quality transparency
- GPU instancing
- Frustum culling
- Level-of-detail management
- Efficient resource streaming

Develop specific shading models for:

- Foliage
- Grass
- Wood
- Stone
- Plaster
- Cloth
- Leather
- Metal
- Fruit
- Water
- Skin
- Magical materials

Pay particular attention to foliage translucency and sunlight filtering through autumn leaves.

Implement a separate first-person rendering treatment for visible hands and weapons to preserve readable composition and avoid environmental clipping.

Ensure first-person objects receive lighting consistent with the surrounding environment.

Support high-resolution screenshots, deterministic camera placement, debug visualization, and renderer inspection.

The renderer must be evaluated using actual captured gameplay frames throughout development.

---

# 7. ASSET PRODUCTION

You may acquire free assets from the internet.

Only use assets whose licenses permit the intended commercial game distribution and modification.

Prefer CC0 and explicitly permissive commercial-use licenses.

Maintain a machine-readable asset provenance manifest recording:

- Asset name
- Author
- Original source URL
- License
- Download date
- Required attribution
- Modifications
- Final asset location

Preserve required license and attribution files.

Do not use extracted commercial game assets, copyrighted characters, unlicensed models, or assets with unclear provenance.

Use Blender to create and modify assets.

Build repeatable Blender Python pipelines for producing families of related assets, including:

- Trees
- Foliage
- Grass
- Flowers
- Crops
- Mushrooms
- Rocks
- Buildings
- Bridges
- Fences
- Windmills
- Furniture
- Agricultural machinery
- Weapons
- Enemies
- Characters
- First-person hands
- Environmental props
- Destructible objects

Procedural production is encouraged.

The resulting assets must exhibit intentional artistic variation.

Develop production tools that allow explicit control over silhouettes, shape language, proportions, material assignments, surface details, and color distribution.

Use hand-authored geometry and textures wherever procedural methods fail to achieve the desired quality.

Normalize all acquired assets to the game's established visual language.

Implement automated validation for:

- Scale
- Orientation
- Missing textures
- Invalid meshes
- Skeleton compatibility
- Animation integrity
- Material assignments
- Collision geometry
- LOD availability
- Texture resolution
- Asset licensing
- Runtime compatibility

Maintain source assets separately from optimized runtime assets.

---

# 8. PLAYER CHARACTERS

Implement four complete playable characters.

Each character must have a distinct first-person appearance, movement profile, weapon, resource system, passive ability, gameplay strategy, animations, sound treatment, and item interactions.

Each character has a primary attack, secondary attack, and four active abilities.

## 8.1 The Orchard Witch

Primary visual reference: attached image.

Weapon: twisted applewood staff with a suspended enchanted apple, thorn branches, brass crescent blade, and hanging bell.

First-person appearance:

- Deep indigo embroidered sleeves
- Fingerless leather gloves
- Gold botanical embroidery
- Agricultural charms
- Visible casting gestures

Resource: Sap.

Primary attack: Seed Volley
Fire rapidly regenerating magical seeds.

Secondary attack: Germinate
Trigger the growth and detonation of planted seeds.

Q — Wild Bloom
Grow explosive flowers in an area.

E — Thorn Ring
Summon a rotating defensive barrier of thorns.

Shift — Rootstep
Travel rapidly through the ground and emerge in a burst of roots.

R — Harvest Moon
Temporarily cause planted seeds and magical plants to reproduce and trigger additional growth effects.

Passive — Fertile Ground
Defeated enemies leave fertile patches that enhance plant abilities.

Gameplay identity:
Projectile multiplication, delayed detonations, chain reactions, area control.

## 8.2 The Reaper

Weapon: oversized harvesting scythe.

Resource: Harvest.

Primary attack: Sweeping melee strikes.

Secondary attack: Charged execution strike.

Q — Reaping Arc
Launch a traveling crescent of cutting energy.

E — Gather
Pull surrounding enemies inward.

Shift — Furrow
Dash through enemies while cutting a path.

R — Final Harvest
Enter an empowered state with extended reach, accelerated attacks, and execution effects.

Passive — Bountiful
Defeated enemies generate harvest energy that sustains combat.

Gameplay identity:
Aggressive close-range combat, momentum, lifesteal, execution chains.

## 8.3 The Huntsman

Weapon: handcrafted recurve bow.

Resource: Focus.

Primary attack: Variable-charge arrows.

Secondary attack: Precision aiming.

Q — Splintershot
Fire an arrow that fragments upon impact.

E — Hunting Companion
Summon a fox companion.

Shift — Hunter's Bound
Perform an agile directional leap.

R — Wild Hunt
Temporarily summon spectral hunting companions and empower precision hits.

Passive — Keen Eye
Repeated precision hits build critical damage and focus.

Gameplay identity:
Precision, positioning, mobility, weak-point exploitation, companion interactions.

## 8.4 The Scarecrow

Weapon: hooked agricultural implements and supernatural crow magic.

Resource: Dread.

Primary attack: Launch spectral crows.

Secondary attack: Close-range hooked strike.

Q — Murder
Release a flock of attacking crows.

E — Effigy
Create a decoy that attracts enemies and absorbs damage.

Shift — Scatter
Disperse into a flock and reform elsewhere.

R — Terror of the Fields
Transform the surrounding area into a supernatural field that amplifies fear and crow attacks.

Passive — Unsettling Presence
Nearby frightened enemies increase player power.

Gameplay identity:
Crowd control, deception, summoned creatures, fear, unconventional mobility.

---

# 9. FIRST-PERSON GAME FEEL

Prioritize exceptional responsiveness.

Implement:

- Configurable field of view
- Raw mouse input
- Adjustable sensitivity
- Responsive acceleration
- Air control
- Sprinting
- Jumping
- Coyote time
- Jump buffering
- Slope handling
- Step traversal
- Reliable collision detection
- Character-specific movement abilities
- Smooth camera interpolation
- Responsive weapon animation
- Optional camera bob
- Adjustable camera shake
- Adjustable hit feedback
- Reduced-motion settings

Create complete first-person animation sets for each character:

- Idle
- Locomotion
- Sprint
- Jump
- Landing
- Primary attack
- Secondary attack
- Ability activation
- Recovery
- Weapon inspection
- Damage reaction
- Item interaction
- Death
- Victory

Use properly rigged hands with believable anatomy, grip, finger movement, joint articulation, and weapon contact.

Integrate procedural animation layers for:

- Weapon inertia
- Movement response
- Recoil
- Breathing
- Impact response
- Ability transitions

Combat must feel satisfying even before the player acquires any items.

Every attack should communicate anticipation, release, impact, and recovery through synchronized animation, effects, and feedback.

---

# 10. RUN STRUCTURE

Target a successful run duration of approximately 50–65 minutes.

Each run contains five major regions.

Each region should take approximately 8–13 minutes.

Each region contains:

- A distinct visual identity
- Multiple traversable routes
- Combat encounters
- Optional encounters
- Treasure locations
- Environmental interactions
- A regional progression objective
- A merchant or upgrade opportunity
- A regional boss
- Secrets
- Meaningful risk-reward decisions

Use semi-open environments assembled from authored modular locations.

Avoid repetitive corridors, visibly tiled rooms, and arbitrary disconnected combat arenas.

Environments should feel like believable places that existed before the player arrived.

Create deterministic seeded generation using:

- Authored landmarks
- Authored encounter spaces
- Terrain variation
- Route variation
- Landmark placement
- Prop distribution
- Encounter composition
- Item distribution
- Optional objectives
- Environmental events

Preserve intentional composition and sightlines.

Each region must have at least three substantially different layout configurations and enough modular variation to support repeated runs.

Implement automated validation of generated environments for connectivity, traversal, objective accessibility, spawn validity, collision integrity, and progression.

---

# 11. ENVIRONMENTS

## Region 1 — Cider Hill

Recreate the environment depicted in the attached reference.

This is the visual benchmark for the entire project.

Include:

- Terraced apple orchards
- Red and orange apple trees
- Golden wheat fields
- White stone windmills
- Red canvas windmill sails
- Weathered timber-framed cottages
- Cobblestone roads
- Stone bridges
- Flowing streams
- Rural fencing
- Pumpkin patches
- Mountain vistas
- Autumn foliage
- Agricultural carts
- Apple crates
- Wildflowers
- Falling leaves
- Distant settlements

Primary objective:
Reactivate three mechanisms to awaken the ancient windmill.

Boss:
The Harvest Warden, a towering animated scarecrow constructed from agricultural machinery, straw, timber, and enchanted harvest equipment.

## Region 2 — Bellweather Village

A dense rural village holding an abandoned harvest festival.

Include:

- Market squares
- Festival banners
- Narrow streets
- Rooftop routes
- Bakeries
- Taverns
- Workshops
- Canals
- Bell towers
- Abandoned festival tables
- Animated festival decorations
- Interior spaces

Primary objective:
Ring the village bells to break the festival's enchantment.

Boss:
The Festival King, an enormous animated festival effigy incorporating masks, ribbons, instruments, and enchanted decorations.

## Region 3 — The Amberwood

An ancient forest where autumn has grown beyond natural proportions.

Include:

- Enormous twisting trees
- Dense golden foliage
- Giant mushrooms
- Moss-covered ruins
- Elevated root pathways
- Forest shrines
- Shallow ponds
- Filtered sunlight
- Magical spores
- Hidden clearings
- Vertical traversal

Primary objective:
Restore three corrupted woodland shrines.

Boss:
The Hollow Stag, an enormous supernatural deer with branching antlers supporting an entire miniature autumn canopy.

## Region 4 — The High Abbey

An isolated limestone monastery built across mountain peaks.

Include:

- Cliffside architecture
- Suspended bridges
- Bell towers
- Ancient machinery
- Monastic gardens
- Libraries
- Courtyards
- Distant valleys
- High winds
- Early frost
- Falling leaves mixed with snow

Primary objective:
Realign the monastery's seasonal mechanisms.

Boss:
The Keeper of Seasons, a floating armored guardian manipulating wind, falling leaves, frost, and enormous mechanical rings.

## Region 5 — The Last Orchard

A supernatural landscape surrounding the final living tree.

Include:

- Enormous roots
- Floating fragments of terrain
- Endless fields of golden grass
- Suspended leaves
- Fragments of previous regions
- Impossible waterfalls
- Golden atmospheric lighting
- Encroaching winter
- A colossal tree visible throughout the region

Primary objective:
Reach the heart of the last living tree.

Final boss:
The Winter Crown, a multi-phase supernatural manifestation of the approaching winter.

Create a dramatic final encounter that tests the player's accumulated build, movement mastery, positioning, and knowledge of combat mechanics.

Implement a complete ending sequence and run summary.

---

# 12. ENEMY PRODUCTION

Implement at least 24 distinct standard enemy archetypes, additional elite variants, and five fully developed bosses.

Include:

- Straw scarecrows
- Pumpkin crawlers
- Animated pitchforks
- Possessed farm equipment
- Apple spirits
- Hay golems
- Harvest wisps
- Enchanted crows
- Festival puppets
- Animated masks
- Living lanterns
- Bread golems
- Woodland archers
- Mushroom creatures
- Root stranglers
- Bark knights
- Forest spirits
- Thorn beasts
- Abbey sentinels
- Animated armor
- Bell spirits
- Frostbound monks
- Winter wolves
- Seasonal apparitions

Each enemy requires:

- A readable visual silhouette
- A unique gameplay role
- Complete movement animation
- Attack animations
- Telegraph animations
- Damage feedback
- Death animation or destruction behavior
- Distinct attack effects
- Appropriate audio feedback
- Navigation
- Collision
- Combat decision-making
- Difficulty scaling
- Encounter integration

Develop complementary enemy behaviors.

Use combinations of:

- Pursuit
- Ranged attacks
- Flanking
- Area denial
- Charging
- Shielding
- Summoning
- Supporting
- Ambushing
- Flying
- Retreating
- Coordinated attacks

Enemy attacks must be readable and avoid unavoidable damage.

Implement an encounter director that manages spawn budgets, pacing, active threat, encounter composition, and difficulty.

Prevent enemies from visibly appearing directly in front of the player without a deliberate spawning effect.

Bosses require multiple phases, distinct mechanics, telegraphed attacks, bespoke arenas, and memorable introductions and defeats.

---

# 13. ITEM AND SYNERGY SYSTEM

This is the central source of replayability.

Implement at least 100 mechanically functional and distinct collectible items.

Target:

- 40 common items
- 30 uncommon items
- 20 rare items
- 10 legendary items

A successful run should ordinarily produce approximately 40–70 item acquisitions, including duplicates.

Items stack.

Duplicate acquisitions must meaningfully improve their associated effects.

Use explicit stacking behavior appropriate to each item:

- Additive
- Multiplicative
- Hyperbolic
- Probability combination
- Additional charges
- Additional projectiles
- Increased effect frequency
- Increased effect magnitude
- Extended duration
- Additional targets
- Improved transformation

Create a composable gameplay effect system supporting interactions through events such as:

- Attack
- Hit
- Critical hit
- Projectile creation
- Projectile impact
- Ability activation
- Movement
- Jump
- Dash
- Damage received
- Healing
- Shield break
- Enemy death
- Status application
- Item pickup
- Resource expenditure
- Resource restoration

Support independently attributable damage, effect ownership, proc coefficients, chained effects, and controlled recursion.

Ensure powerful interactions are allowed to occur naturally.

Prevent infinite recursion, integer overflow, uncontrolled memory growth, and catastrophic performance degradation.

Use deterministic effect resolution and explicit simulation budgets.

Avoid arbitrary restrictions that remove the enjoyment of discovering powerful builds.

## Required example items

Implement these items and develop the remaining catalog to the same standard.

### Golden Apple
Increase maximum health with each stack.

### Honeycomb
Periodically regenerate health. Additional stacks improve regeneration.

### Acorn
Grant armor while moving.

### Swallow Feather
Grant an additional midair jump per stack.

### Spotted Mushroom
Create a healing spore cloud when remaining stationary.

### Horseshoe
Increase the probability of beneficial random effects.

### Split Seed
Projectiles have a chance to split into additional projectiles.

### Lightning Rod
Critical hits release chain lightning.

### Rotten Apple
Defeated enemies explode into poisonous fragments.

### Copper Bell
Ability activation produces a damaging shockwave.

### Pumpkin Lantern
Defeated enemies have a chance to spawn a temporary allied pumpkin creature.

### Glass Orchard
Greatly increase damage while reducing maximum health.

### Endless Basket
Periodically duplicate a recently collected common item during the current run.

### Thorn Crown
Reflect incoming damage as radial projectiles.

### Autumn Gale
Dashing creates a traveling vortex that carries projectiles.

### Wild Yeast
Status effects spread to surrounding enemies.

### Cider Press
Excess healing is converted into temporary shields.

### Clockwork Sparrow
Periodically repeat the player's most recent basic attack.

### Harvest Scissors
Critical kills reduce active ability cooldowns.

### The Last Leaf
Survive otherwise lethal damage once per acquired stack and release a devastating magical burst.

## Required emergent interactions

The system must support combinations such as:

- Splitting projectiles triggering chain lightning.
- Chain lightning applying poison.
- Poison deaths creating explosions.
- Explosions spawning allied creatures.
- Allied creature attacks triggering compatible item effects.
- Dash abilities creating projectile-carrying vortices.
- Healing becoming shields.
- Shield destruction creating damaging effects.
- Critical kills resetting abilities.
- Ability activations triggering additional attacks.

These interactions must emerge from the underlying effect system.

Avoid manually implementing every possible item combination as individual special cases.

Design items to modify how the player behaves and what the player can accomplish.

Ensure that a late-game build can look and feel dramatically different from its starting state.

---

# 14. PROGRESSION AND ECONOMY

Implement:

- Run-specific currency
- Treasure chests
- Item shops
- Randomized merchant inventory
- Item rerolls
- Sacrificial shrines
- Risk-reward encounters
- Elite enemy rewards
- Boss rewards
- Hidden treasure
- Optional challenge objectives
- Item choice events
- Item recycling
- Item rarity
- Character unlocks
- Achievement-based unlocks
- Persistent character and item records

Favor horizontal progression.

Permanent unlocks should expand the range of available mechanics, items, characters, and challenges.

Keep successful completion primarily dependent on player skill, decisions, and acquired build.

Implement at least five difficulty levels with mechanically meaningful escalation.

Include an optional endless mode unlocked through successful completion.

---

# 15. HUD AND USER INTERFACE

Use the attached reference as the governing HUD design.

Reproduce its composition, visual hierarchy, scale, colors, ornamental language, typography, and hand-printed appearance.

Develop a custom in-game interface using wgpu.

Use a coherent visual vocabulary of:

- Dark indigo ink
- Warm ivory lettering
- Irregular printed borders
- Botanical engraving
- Woodcut illustrations
- Harvest symbols
- Restrained gold accents
- Handcrafted iconography

## Top left

- Regional sun emblem
- Current region name
- Current objective
- Objective progress

## Top center

- Collected item icons
- Stack counts
- Rarity indicators
- Acquisition animations

Support the full inventory without consuming excessive screen space.

Provide an expanded inventory overlay.

## Top right

- Run timer
- Currency
- Circular illustrated minimap
- Player heading
- Objective markers
- Discovered landmarks
- Relevant points of interest

The minimap must be generated from actual environment data.

## Bottom left

- Illustrated character portrait
- Health bar
- Numerical health
- Character-specific resource bar
- Shield indicators
- Relevant status effects

## Bottom center

- Four character-specific illustrated ability icons
- Keybindings
- Cooldown displays
- Charge availability
- Activation feedback

## Bottom right

- Weapon resource
- Ammunition
- Charge state
- Character-specific combat indicators

## Center

- Context-sensitive crosshair
- Hit confirmation
- Target health
- Interaction prompts
- Damage indicators

Create original, consistently styled icons for every item, ability, and interface action.

Implement responsive UI scaling for multiple resolutions, aspect ratios, and display densities.

Implement complete menus:

- Title screen
- Character selection
- Difficulty selection
- Settings
- Controls
- Pause
- Inventory
- Item encyclopedia
- Enemy encyclopedia
- Achievement collection
- Run history
- Death summary
- Victory summary
- Credits

Every menu must share the game's established artistic identity.

Do not ship developer UI as production UI.

---

# 16. AUDIO

Implement a complete spatial audio system and audio mixing architecture.

Provide appropriate licensed sound effects for:

- Footsteps across different surfaces
- Weapon handling
- Attacks
- Projectile movement
- Magical effects
- Enemy movement
- Enemy attacks
- Damage
- Death
- Item acquisition
- Environmental interactions
- Wind
- Leaves
- Water
- Wildlife
- Machinery
- Bells
- Interface interactions

Implement environmental ambience, distance attenuation, sound variation, concurrency management, and separate volume controls.

Support region-specific musical playback and combat transitions using music supplied by the project owner or separately authorized for use.

Do not generate music through code or obtain protected music from external sources.

Keep the game functional without music files and document the expected integration points.

---

# 17. SAVING AND PERSISTENCE

Implement:

- Persistent player profiles
- Settings persistence
- Unlock persistence
- Achievement persistence
- Run history
- Seed recording
- Mid-run save and resume
- Crash recovery
- Save versioning
- Save migration
- Corruption detection
- Backup recovery

Ensure that saving and resuming preserves gameplay state, acquired items, generated environments, enemy state, objectives, and random number generator state.

---

# 18. PERFORMANCE TARGETS

Establish a target of:

- 1080p at 60 FPS on a GTX 1660-class GPU or equivalent.
- 1440p at 60 FPS on an RTX 3060-class GPU or equivalent.
- Higher frame rates on more capable hardware.

Treat these as engineering targets requiring measurement.

Implement scalable quality settings for:

- Shadows
- Vegetation density
- Terrain detail
- Ambient occlusion
- Particle density
- Reflections
- Antialiasing
- Draw distance
- Texture resolution
- Render resolution

Implement profiling for:

- CPU frame time
- GPU frame time
- Simulation time
- Rendering passes
- Draw calls
- Triangle count
- Active entities
- Particle count
- Memory consumption
- Asset loading
- Frame-time distribution

Create late-game stress tests that exercise extreme projectile counts, chained effects, enemy populations, and item interactions.

Maintain smooth frame pacing.

Report actual measurements separately from expected performance.

---

# 19. AUTOMATED VERIFICATION

Develop comprehensive automated verification throughout production.

Include:

- Unit tests
- Integration tests
- Property-based tests
- Deterministic simulation tests
- Item interaction tests
- Save and load tests
- Procedural generation tests
- Asset validation
- Render regression tests
- Performance benchmarks
- Full-run simulation tests
- Input replay
- Automated gameplay agents
- Crash detection
- Memory stability tests

Provide a development mode capable of:

- Loading any region
- Spawning any enemy
- Spawning any boss
- Granting any item
- Constructing arbitrary builds
- Freezing simulation
- Advancing simulation by individual ticks
- Teleporting the player
- Selecting deterministic seeds
- Changing time and lighting
- Placing cameras
- Capturing screenshots
- Recording gameplay
- Visualizing collision
- Visualizing navigation
- Inspecting active effects
- Inspecting performance

Ensure automated gameplay agents can exercise complete runs using actual gameplay systems.

Do not bypass objective completion, combat, or progression in tests intended to establish full-run playability.

Use statistical simulation to inform balance.

Verify that every character can complete every region and defeat every boss.

Verify all items have functional, observable effects.

Verify that every item can stack according to its specified rules.

Verify that generated worlds remain traversable across a substantial set of seeds.

---

# 20. VISUAL QUALITY CONTROL

This is a mandatory production discipline.

Frequently launch the actual game, capture screenshots, and inspect the resulting images.

Use independent vision-capable review agents whenever available.

Compare rendered screenshots directly against the reference image.

Evaluate:

- Composition
- Silhouette quality
- Modeling quality
- Texture quality
- Lighting
- Color relationships
- Atmospheric depth
- Material differentiation
- Foliage density
- Environmental storytelling
- Character anatomy
- Weapon presentation
- Enemy readability
- Animation quality
- HUD fidelity
- Overall artistic cohesion

Maintain a persistent visual evidence directory organized by milestone and date.

Capture multiple views, including:

- Reference-matching camera composition
- Reverse camera angle
- Close-up environmental details
- Distant environment
- Active combat
- Late-game combat
- Every playable character
- Every region
- Every boss
- Every major menu

Do not rely exclusively on quantitative image similarity measurements.

Perform qualitative visual review.

Identify the most significant visible shortcomings, create corrective tasks, implement improvements, and capture updated evidence.

Repeat this process throughout production.

An implementation that renders correctly but looks substantially inferior to the artistic reference requires further work.

---

# 21. PRODUCTION MILESTONES

Create these milestones in Workgraph, decomposed into actionable tasks.

## Milestone 1 — Reproducible foundation

Deliver:

- Cargo workspace
- Native executable
- Window and input handling
- wgpu rendering
- Asset pipeline
- Automated build
- Test infrastructure
- Screenshot capture
- Development tooling

Acceptance:
A clean checkout can build, launch, load a 3D scene, receive input, and capture a rendered frame.

## Milestone 2 — Cider Hill visual benchmark

Deliver the actual reference scene in interactive 3D.

Include:

- Windmill
- Orchard terraces
- Mountains
- Village
- Stream
- Bridge
- Roads
- Autumn trees
- Wheat
- Props
- Lighting
- Atmospheric effects
- Orchard Witch hands
- Applewood staff
- Scarecrow
- Pumpkin creatures
- Reference-matching HUD

Acceptance:
The reference composition can be reproduced from a real gameplay camera, and the player can freely explore the environment.

Conduct a detailed visual comparison and resolve major visual discrepancies before scaling environment production.

## Milestone 3 — Complete combat foundation

Deliver:

- Responsive player movement
- Orchard Witch combat
- Complete first-person animations
- Enemy combat
- Damage and health
- Ability system
- Item effect system
- Representative item synergies
- Combat feedback

Acceptance:
A player can fight, move, acquire items, combine effects, defeat enemies, and die through actual gameplay.

## Milestone 4 — Complete first region

Deliver:

- Full Cider Hill generation
- All regional objectives
- Full regional encounter director
- Merchant
- Treasure
- Secrets
- Regional boss
- Region transition

Acceptance:
A player can start a run and complete the entire first region without developer intervention.

## Milestone 5 — Complete gameplay systems

Deliver:

- All four characters
- Full item catalog
- Complete economy
- Status effects
- Full progression systems
- Complete save system
- Difficulty scaling
- Full HUD behavior

Acceptance:
Every character and item is playable, testable, and integrated into the same underlying simulation.

## Milestone 6 — Complete world production

Deliver:

- All five regions
- All modular environments
- All enemy archetypes
- All five bosses
- Final encounter
- Ending
- Run completion

Acceptance:
A human player can launch the game, complete a full run, defeat the final boss, view the ending, and begin another run.

## Milestone 7 — Complete presentation

Deliver:

- All menus
- All animations
- Complete sound-effect integration
- Complete visual effects
- Complete item illustrations
- Character portraits
- Environmental polish
- Accessibility settings
- Controller support
- Achievement and unlock presentation

Acceptance:
The entire game presents a consistent production-quality experience without visible placeholders.

## Milestone 8 — Balance and replayability

Deliver:

- Automated full-run simulations
- Item balance analysis
- Encounter balance analysis
- Character balance analysis
- Difficulty progression
- Run duration tuning
- Endless mode
- Replayability improvements

Acceptance:
All characters have viable builds, runs produce meaningful variation, and successful standard runs generally fall within the intended duration.

## Milestone 9 — Optimization and release

Deliver:

- Performance optimization
- Comprehensive defect resolution
- Cross-platform builds
- Packaged executable distributions
- License compliance
- Credits
- Installation instructions
- Final documentation
- Final visual evidence
- Complete verification report

Acceptance:
The game can be installed and played independently of the development environment on verified target platforms.

---

# 22. DEFINITION OF DONE

The game is complete when:

- All four characters are fully playable.
- All five regions are fully implemented.
- All five bosses are fully implemented.
- At least 24 distinct enemy archetypes exist.
- At least 100 distinct functional items exist.
- Item stacking and emergent interactions work.
- Procedural runs are traversable and meaningfully varied.
- A complete standard run is playable from beginning to end.
- The final boss and ending are implemented.
- Persistent progression works.
- Saving and resuming work.
- All production menus work.
- All required animations exist.
- Visual effects are complete.
- Sound effects are integrated.
- The reference artistic direction is consistently maintained.
- No production content depends on visible placeholders.
- Performance has been measured.
- Critical defects have been resolved.
- Asset provenance is documented.
- Automated verification passes.
- Release builds are packaged.
- The project can be reproduced from source.
- Actual gameplay evidence establishes the above claims.

Never substitute the existence of a system for the existence of its finished content.

A procedural generation system does not satisfy the environment requirement by itself.

An animation system does not satisfy the animation requirement by itself.

An item framework does not satisfy the item catalog requirement by itself.

A rendering engine does not satisfy the artistic requirement by itself.

A successful compilation does not establish playability.

A passing automated test suite does not establish visual quality or enjoyment.

---

# 23. AUTONOMOUS EXECUTION

You have authority to make routine technical, artistic, implementation, and production decisions consistent with this mandate.

Resolve ambiguity using the reference image and the established design pillars.

Use substantial parallelism where beneficial.

Continuously integrate completed work.

Fix underlying causes of defects.

Replace inadequate implementations when appropriate.

Do not reduce scope because a feature is difficult.

Do not silently relax acceptance criteria.

Do not manufacture verification evidence.

Do not report expected results as observed results.

Do not declare completion while major content remains unfinished.

When a genuine external dependency blocks a task, document the blocker and continue independent work.

When the current execution session approaches its limits, persist the complete production state and provide an explicit continuation record identifying the next executable tasks.

At the beginning of every subsequent session, recover production state from Workgraph and the repository, verify existing progress, and continue toward completion.

Avoid repeatedly redesigning completed architecture unless evidence demonstrates that a change is necessary.

Prioritize visible, playable improvements throughout development.

The deliverable is Permanent Autumn, a complete game.

Begin production now.
