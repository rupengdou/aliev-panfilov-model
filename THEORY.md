# The Aliev-Panfilov Model: Theory, Derivation, and Applications

The **Aliev-Panfilov (AP) model** is a minimal two-variable reaction-diffusion model designed to reproduce the essential electrical behavior of cardiac tissue—fast excitation, a sustained plateau, gradual repolarization, refractoriness, and realistic spiral-wave dynamics—at a fraction of the computational cost of detailed biophysical ion-channel models.

---

## 1. Origin and Historical Context

In 1952, **Hodgkin and Huxley** introduced a four-variable ODE model describing action potentials in the giant squid axon by explicitly modeling sodium ($\mathrm{Na}^+$) and potassium ($\mathrm{K}^+$) ionic currents. Later cardiac models (such as Beeler-Reuter, 1977, and Luo-Rudy, 1991) extended this framework to dozens of variables and ionic channels. While biophysically accurate, they are expensive to simulate on large 2D grids or 3D meshes.

In the early 1960s, **FitzHugh** (1961) and **Nagumo et al.** (1962) distilled excitability down to two variables (the **FitzHugh-Nagumo**, or **FHN**, model): a fast voltage-like variable and a slow recovery variable. FHN captures nerve impulses well, but it falls short for heart muscle in three important ways:

1. **Unrealistic hyperpolarization**: After an action potential, FHN drops sharply below resting potential, whereas ventricular cardiac cells return smoothly to rest.
2. **Wrong action potential shape**: Cardiac cells stay depolarized in a long **plateau phase** before repolarizing; FHN peaks and falls back quickly.
3. **Poor restitution properties**: In real heart tissue, the duration of an action potential depends strongly on the rest interval since the previous beat (**action potential duration restitution**). This property governs whether spiral waves remain stable or break up into chaotic fibrillation.

In 1996, **Rubin R. Aliev** and **Alexander V. Panfilov** published *"A simple two-variable model of cardiac excitation"* (*Chaos, Solitons & Fractals*, 7(3), 293–301). They modified the FHN framework to stay strictly dimensionless with just two variables while reproducing cardiac action potential morphology, zero hyperpolarization, and realistic restitution curves.

---

## 2. Core Mathematical Concepts

### 2.1 Excitable Media
An **excitable medium** is a spatially distributed system with three qualitative states:
- **Resting (excitable)**: Stable equilibrium ($u = 0, v = 0$). Small perturbations decay back to rest.
- **Excited (active)**: A perturbation above a threshold $a$ triggers a rapid, all-or-nothing surge to $u \approx 1$.
- **Refractory**: After excitation, a slow recovery variable $v$ rises and temporarily prevents the cell from firing again until it relaxes back toward zero.

Because each cell couples to its neighbors through diffusion, an excited cell triggers adjacent resting cells, producing a self-propagating traveling wave.

### 2.2 Reaction-Diffusion PDE
A continuous 2D sheet of tissue is governed by a **reaction-diffusion partial differential equation**:

$$\frac{\partial u}{\partial t} = \underbrace{D \nabla^2 u}_{\text{diffusion}} + \underbrace{f(u, v)}_{\text{local reaction}} + I_{\text{stim}}(x, y, t)$$

- $u(x, y, t)$: Normalized transmembrane potential ($0$ = rest, $1$ = peak depolarization).
- $v(x, y, t)$: Slow dimensionless recovery variable (analogous to aggregate outward repolarizing currents).
- $\nabla^2 u = \frac{\partial^2 u}{\partial x^2} + \frac{\partial^2 u}{\partial y^2}$: The 2D **Laplacian operator**, measuring how much a cell's voltage differs from the average of its neighbors. Where neighbors are higher, $\nabla^2 u > 0$ and voltage flows in.
- $D$: Effective diffusion coefficient (captures gap-junction coupling between cells).

### 2.3 Fast-Slow Dynamics and Phase Plane
The AP model is a **fast-slow system**: $u$ changes much faster than $v$. Viewing $(u, v)$ in the phase plane clarifies every phase of a heartbeat:
- **Upstroke**: $u$ jumps horizontally from $0$ to $1$ while $v$ barely moves.
- **Plateau**: The state slowly slides leftward along the upper branch of the $u$-nullcline while $v$ grows.
- **Repolarization**: Once $v$ becomes high enough to pass the "knee" of the $u$-nullcline, $u$ drops rapidly back toward $0$.
- **Recovery (diastole)**: $v$ slowly decays back to $0$ along $u \approx 0$, restoring excitability.

### 2.4 Boundary Conditions (Neumann / Zero-Flux)
At the physical edge of heart tissue—and at the border of any **scarred or ablated region**—no electrical current can leave the tissue. Mathematically, this is a **homogeneous Neumann (zero-flux) boundary condition**:

$$\mathbf{n} \cdot \nabla u = 0$$

where $\mathbf{n}$ is the outward normal vector on the boundary. In a finite-difference grid, this simply means any missing or blocked neighbor takes the same value as the center cell itself, yielding zero flux across that face.

---

## 3. Step-by-Step Derivation of the Aliev-Panfilov Equations

### Step 1: Start from the Cable Equation
Cardiac tissue is modeled as a continuum of electrically coupled cells (the **monodomain equation**):

$$C_m \frac{\partial V}{\partial t} = \nabla \cdot (\sigma \nabla V) - I_{\text{ion}}(V, \mathbf{w}) + I_{\text{stim}}$$

Here $C_m$ is membrane capacitance per unit area, $\sigma$ is tissue conductivity, $V$ is membrane voltage (in mV), and $I_{\text{ion}}$ is the total ionic current across the membrane.

For homogeneous, isotropic 2D tissue, dividing by $C_m$ gives:

$$\frac{\partial V}{\partial t} = D_V \nabla^2 V - \frac{I_{\text{ion}}}{C_m} + \frac{I_{\text{stim}}}{C_m}$$

### Step 2: Normalize Voltage (Dimensionless Variable $u$)
Define a normalized transmembrane potential $u$ scaled between the resting potential $V_{\text{rest}}$ and peak action potential $V_{\text{max}}$:

$$u = \frac{V - V_{\text{rest}}}{V_{\text{max}} - V_{\text{rest}}} \implies u \in [0, 1]$$

Under this scaling, resting potential is $u = 0$ and peak depolarization is $u = 1$.

### Step 3: Build the Fast Ionic Current (Cubic Term)
To produce an all-or-nothing excitability threshold at $u = a$ (with $0 < a < 1$), we need a polynomial reaction term with three roots:
- $u = 0$ (stable resting state),
- $u = a$ (unstable excitation threshold),
- $u = 1$ (stable excited state).

The simplest polynomial with these roots is the cubic:

$$f_0(u) = -k u (u - a)(u - 1)$$

where $k > 0$ controls the steepness (speed) of the upstroke. Checking the sign:
- For $0 < u < a$: $f_0(u) < 0$, so small perturbations are pulled back to $0$.
- For $a < u < 1$: $f_0(u) > 0$, so voltage shoots rapidly up to $1$.
- For $u > 1$: $f_0(u) < 0$, pulling overshoot back to $1$.

### Step 4: Add the Repolarizing Recovery Current ($-uv$)
In FitzHugh-Nagumo, recovery enters linearly as $-v$. That causes $u$ to go negative after returning to $0$ (hyperpolarization), because $-v < 0$ even when $u = 0$.

Aliev and Panfilov solved this elegantly by multiplying the recovery variable by $u$:

$$f(u, v) = -k u (u - a)(u - 1) - u v$$

Because the recovery term vanishes whenever $u = 0$, the membrane **cannot hyperpolarize below rest** ($u$ stays in $[0, 1]$). Meanwhile, when $u > 0$ and $v$ builds up, $-uv$ pulls $u$ steadily downward to terminate the plateau.

Putting Steps 3 and 4 together gives the **first AP equation**:

$$\frac{\partial u}{\partial t} = D \nabla^2 u - k u (u - a)(u - 1) - u v + I_{\text{stim}}$$

### Step 5: Design the Recovery Equation ($v$)
In FHN, $\frac{\partial v}{\partial t} = \epsilon(u - \gamma v)$. For cardiac tissue, this linear form makes recovery too fast during the plateau and fails to match the measured restitution curve.

Aliev and Panfilov replaced it with two refinements:

1. **Non-linear $v$-nullcline**: Instead of a straight line, set the steady-state target for $v$ to $-k u (u - a - 1)$:
   $$-v - k u (u - a - 1) = 0 \implies v = k u (1 + a - u)$$
   This parabola equals $0$ at $u = 0$ and stays positive throughout $u \in (0, 1)$, matching the strong outward current needed during the plateau without driving $v$ negative at rest.

2. **State-dependent relaxation rate $\epsilon(u, v)$**:
   $$\epsilon(u, v) = \epsilon_0 + \frac{\mu_1 v}{u + \mu_2}$$
   - When $u$ is near $1$ (during the plateau), the denominator $u + \mu_2$ is large, so $\epsilon(u, v)$ stays small and $v$ changes **slowly**—creating a broad, realistic cardiac plateau.
   - When $u$ drops back toward $0$ (during repolarization), the denominator shrinks to $\mu_2$, boosting $\epsilon(u, v)$ so $v$ recovers quickly enough to match experimental restitution curves.

This gives the **second AP equation**:

$$\frac{\partial v}{\partial t} = \left(\epsilon_0 + \frac{\mu_1 v}{u + \mu_2}\right)\Big(-v - k u (u - a - 1)\Big)$$

### Step 6: Complete Dimensionless System & Standard Parameters
Together, the 2D Aliev-Panfilov system is:

$$\frac{\partial u}{\partial t} = D \nabla^2 u - k u (u - a)(u - 1) - u v + I_{\text{stim}}$$

$$\frac{\partial v}{\partial t} = \left(\epsilon_0 + \frac{\mu_1 v}{u + \mu_2}\right)\Big(-v - k u (u - a - 1)\Big)$$

Note that in the original 1996 paper, dimensionless units can be rescaled to physical cardiac units (for example, $1\text{ time unit} \approx 12.9\text{ ms}$ and $V\text{ (mV)} \approx 100 u - 80$).

| Parameter | Typical Value | Physical / Qualitative Role |
| :--- | :--- | :--- |
| $k$ | `8.0` | Upstroke steepness and maximum action potential amplitude scaling |
| $a$ | `0.15` | Excitation threshold; lower $a$ makes tissue easier to excite |
| $\epsilon_0$ | `0.002` | Baseline recovery rate (controls plateau duration) |
| $\mu_1$ | `0.2` | Strength of restitution feedback in recovery rate |
| $\mu_2$ | `0.3` | Prevents division by zero when $u = 0$ and tunes recovery speed near rest |
| $D$ | `1.0` | Diffusion strength (gap-junction coupling; controls wave speed) |

---

## 4. Numerical Discretization (2D Grid)

To solve the PDE on a 2D array of cells with uniform spacing $\Delta x = \Delta y = h$ and time step $\Delta t$:

### 4.1 Finite-Difference Laplacian Stencils
- **5-point stencil** (simplest):
  $$\nabla^2 u_{i,j} \approx \frac{u_{i+1,j} + u_{i-1,j} + u_{i,j+1} + u_{i,j-1} - 4 u_{i,j}}{h^2}$$
  Fast and easy to implement, though waves travel slightly faster along the cardinal axes than diagonally (slight squareness on spiral cores).

- **Isotropic 9-point stencil** (smoother rotation):
  $$\nabla^2 u_{i,j} \approx \frac{4(u_{i+1,j} + u_{i-1,j} + u_{i,j+1} + u_{i,j-1}) + (u_{i+1,j+1} + u_{i+1,j-1} + u_{i-1,j+1} + u_{i-1,j-1}) - 20 u_{i,j}}{6 h^2}$$
  Reduces grid anisotropy so spiral waves rotate symmetrically in all directions.

### 4.2 Explicit Time-Stepping & Stability
- **Explicit Euler**:
  $$u^{n+1} = u^n + \Delta t \cdot F(u^n, v^n), \qquad v^{n+1} = v^n + \Delta t \cdot G(u^n, v^n)$$
  For stability of the 2D diffusion term, $\Delta t$ must satisfy the **CFL condition**:
  $$\Delta t \le \frac{h^2}{4D} \quad \text{(5-point stencil)}, \qquad \Delta t \le \frac{3 h^2}{8D} \quad \text{(9-point stencil)}$$
  Because the cubic reaction term $-ku(u-a)(u-1)$ is also stiff (large $k$), choosing a conservative step such as $\Delta t = 0.05$ with $D = 1.0, h = 1.0$ keeps both diffusion and reaction well-behaved.

- **RK2 (Heun's method)**: Computes a predictor Euler step and averages the derivatives at the start and predicted states. It allows slightly larger $\Delta t$ and improves phase accuracy at the cost of two evaluations per step.

### 4.3 Double-Buffering
Because $\nabla^2 u_{i,j}$ reads neighbor values from step $n$, you must not overwrite `u[i, j]` in place while neighbors still need its old value. Maintaining two buffer pairs—reading from `(u_curr, v_curr)` and writing to `(u_next, v_next)`, then swapping—keeps updates mathematically synchronous and avoids borrow-checker conflicts in Rust.

---

## 5. Spiral Waves and Re-Entrant Arrhythmias

A planar wave travels straight across tissue and vanishes at the far boundary. A **spiral wave** forms when a wavefront is **broken** so that it has a free tip touching still-excitable tissue while its trailing edge borders refractory tissue:

1. The free tip cannot advance directly into the refractory zone behind the wave.
2. Instead, it curls around that obstacle into freshly recovered tissue.
3. By the time it completes a full turn, the original region has recovered and can be re-excited—creating a self-sustaining **re-entrant rotor**.

### The S1–S2 Cross-Field Protocol
In both experiments and simulations, the standard way to create a spiral wave is:
1. **S1 stimulus**: Excite a vertical strip along the left edge. A planar wave sweeps right across the grid.
2. **S2 stimulus**: Once the S1 wave has passed the middle of the domain (leaving a refractory tail behind it), apply a rectangular stimulus across the lower-left quadrant.
3. The upper edge of the S2 wave hits the refractory tail of S1 and dies (unidirectional block), while its right edge enters recovered tissue and curls upward—locking into a stable spiral core (a **phase singularity**).

### Anatomical Re-Entry (Ablation Scars)
If a wave encounters a circular **ablated** (blocked) region instead of a smooth sheet, the scar acts as a permanent internal Neumann boundary. A broken wavefront can pin itself around the scar and rotate indefinitely—the exact mechanism behind many **scar-related ventricular tachycardias**.

---

## 6. Applications

- **Cardiac Arrhythmia Modeling**: Studying ventricular tachycardia (stable single spiral) and ventricular fibrillation (spiral breakup into multiple interacting wavelets).
- **Virtual Ablation Planning**: Testing how placing non-conducting lesion lines or scars interrupts or anchors re-entrant rotors before clinical procedures.
- **Restitution and Drug Studies**: Tuning $a$, $\epsilon_0$, and $\mu_1$ to mimic ion-channel blockers or ischemic tissue (where excitability drops and wave conduction slows).
- **Cortical Spreading Depression (CSD)**: Closely related excitable reaction-diffusion models simulate slow waves of neuronal depolarization across the cortex associated with **migraine aura** and secondary brain injury after stroke.
- **Real-Time Interactive Visualization & Benchmarks**: Because AP requires only two floating-point variables per cell and simple arithmetic, it is widely used in real-time teaching tools, browser/desktop simulations, and GPU compute benchmarks.

---

## 7. Reference Reading

- Aliev, R. R., & Panfilov, A. V. (1996). *A simple two-variable model of cardiac excitation*. Chaos, Solitons & Fractals, 7(3), 293–301.
- FitzHugh, R. (1961). *Impulses and physiological states in theoretical models of nerve membrane*. Biophysical Journal, 1(6), 445–466.
- Nagumo, J., Arimoto, S., & Yoshizawa, S. (1962). *An active pulse transmission line simulating nerve axon*. Proceedings of the IRE, 50(10), 2061–2070.
- Panfilov, A. V., & Keener, J. P. (1995). *Re-entry in an anatomical model of the heart*. Chaos, Solitons & Fractals, 5(3–4), 681–689.
