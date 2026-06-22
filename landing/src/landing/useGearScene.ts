import { useEffect, useRef } from 'react';
import type { RefObject } from 'react';
import * as THREE from 'three';
import gsap from 'gsap';

/**
 * React hook that mounts a Three.js 3D dual-gear scene inside the given host div.
 * Ports initGear() from the DC component exactly, including:
 * - Two extruded gears (16 teeth big, 11 teeth small)
 * - Ambient + green point + directional + blue-rim lights
 * - Animation loop (big rotates +, small rotates -)
 * - Parallax with pointermove via GSAP
 * - Entry animation: scale from 0.2 → 1
 * - Full cleanup: cancelAnimationFrame, remove listeners, renderer.dispose(), remove canvas
 *
 * @param hostRef - Ref to the div element that will host the WebGL canvas
 */
export function useGearScene(hostRef: RefObject<HTMLDivElement | null>): void {
  const pxRef = useRef(0);
  const pyRef = useRef(0);

  useEffect(() => {
    const host = hostRef.current;
    if (!host) return;

    const W = host.clientWidth || 620;
    const H = host.clientHeight || 560;

    const scene = new THREE.Scene();
    const camera = new THREE.PerspectiveCamera(38, W / H, 0.1, 100);
    camera.position.set(0, 0, 7);

    const renderer = new THREE.WebGLRenderer({ antialias: true, alpha: true });
    renderer.setPixelRatio(Math.min(window.devicePixelRatio, 2));
    renderer.setSize(W, H);
    host.appendChild(renderer.domElement);

    const gearShape = (teeth: number, outerR: number, rootR: number, holeR: number): THREE.Shape => {
      const shape = new THREE.Shape();
      const step = (Math.PI * 2) / teeth;
      const P = (a: number, r: number): [number, number] => [Math.cos(a) * r, Math.sin(a) * r];
      for (let i = 0; i < teeth; i++) {
        const a = i * step;
        if (i === 0) shape.moveTo(...P(a, rootR));
        else shape.lineTo(...P(a, rootR));
        shape.lineTo(...P(a + step * 0.34, rootR));
        shape.lineTo(...P(a + step * 0.42, outerR));
        shape.lineTo(...P(a + step * 0.58, outerR));
        shape.lineTo(...P(a + step * 0.66, rootR));
      }
      shape.closePath();
      const hole = new THREE.Path();
      hole.absarc(0, 0, holeR, 0, Math.PI * 2, true);
      shape.holes.push(hole);
      return shape;
    };

    const makeGear = (teeth: number, outerR: number, rootR: number, holeR: number, depth: number): THREE.Mesh => {
      const geo = new THREE.ExtrudeGeometry(gearShape(teeth, outerR, rootR, holeR), {
        depth, bevelEnabled: true, bevelThickness: 0.05, bevelSize: 0.045,
        bevelSegments: 2, steps: 1, curveSegments: 20,
      });
      geo.center();
      const mat = new THREE.MeshStandardMaterial({
        color: 0x0e1f31, metalness: 0.9, roughness: 0.32,
        emissive: 0x0a3a1f, emissiveIntensity: 0.55,
      });
      return new THREE.Mesh(geo, mat);
    };

    const group = new THREE.Group();
    const big = makeGear(16, 1.5, 1.24, 0.55, 0.42);
    const small = makeGear(11, 0.92, 0.74, 0.30, 0.34);
    const ang = -0.7;
    const dist = 2.18;
    small.position.set(Math.cos(ang) * dist, Math.sin(ang) * dist, 0.04);
    group.add(big, small);
    group.position.x = 0.3;
    scene.add(group);

    scene.add(new THREE.AmbientLight(0x223344, 0.7));
    const key = new THREE.PointLight(0x4ade80, 1.5, 40);
    key.position.set(3, 2.5, 5);
    scene.add(key);
    const fill = new THREE.DirectionalLight(0xbcd4ff, 0.5);
    fill.position.set(-4, 5, 3);
    scene.add(fill);
    const rim = new THREE.PointLight(0x2a6f8f, 0.8, 40);
    rim.position.set(-3, -2, -4);
    scene.add(rim);

    const baseTilt = -0.5;
    let rafId: number;

    const animate = () => {
      rafId = requestAnimationFrame(animate);
      big.rotation.z += 0.0042;
      small.rotation.z -= 0.0061;
      group.rotation.x = baseTilt + pyRef.current;
      group.rotation.y = pxRef.current;
      renderer.render(scene, camera);
    };
    animate();

    group.scale.set(0.2, 0.2, 0.2);
    gsap.to(group.scale, { x: 1, y: 1, z: 1, duration: 1.5, ease: 'power3.out' });

    const onMove = (e: PointerEvent) => {
      const nx = e.clientX / window.innerWidth - 0.5;
      const ny = e.clientY / window.innerHeight - 0.5;
      gsap.to(pxRef, { current: nx * 0.45, duration: 0.9, ease: 'power2.out', overwrite: true });
      gsap.to(pyRef, { current: ny * 0.3, duration: 0.9, ease: 'power2.out', overwrite: true });
    };
    window.addEventListener('pointermove', onMove);

    const onResize = () => {
      const w = host.clientWidth || 620;
      const h = host.clientHeight || 560;
      camera.aspect = w / h;
      camera.updateProjectionMatrix();
      renderer.setSize(w, h);
    };
    window.addEventListener('resize', onResize);

    return () => {
      cancelAnimationFrame(rafId);
      window.removeEventListener('pointermove', onMove);
      window.removeEventListener('resize', onResize);
      renderer.dispose();
      if (host.contains(renderer.domElement)) {
        host.removeChild(renderer.domElement);
      }
    };
  }, [hostRef]);
}
