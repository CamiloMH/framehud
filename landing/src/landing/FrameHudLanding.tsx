import { useState, useEffect } from 'react';
import './landing.css';
import { Navbar } from './sections/Navbar';
import { Hero } from './sections/Hero';
import { FeaturesCarousel } from './sections/FeaturesCarousel';
import { Customize } from './sections/Customize';
import { HowToUse } from './sections/HowToUse';
import { Download } from './sections/Download';
import { Footer } from './sections/Footer';

/**
 * Root landing page component for FrameHUD.
 * Manages shared state:
 * - fps: live FPS counter fluctuating 139..149 every 900ms
 * - active: currently active carousel card index (0..5)
 *
 * Assembles sections in order: Navbar → Hero → FeaturesCarousel → Customize → HowToUse → Download → Footer.
 */
export function FrameHudLanding() {
  const [fps, setFps] = useState(144);
  const [active, setActive] = useState(0);

  useEffect(() => {
    const id = setInterval(() => {
      const base = 144;
      const next = base + Math.round((Math.random() - 0.5) * 10);
      setFps(next);
    }, 900);
    return () => clearInterval(id);
  }, []);

  return (
    <div style={{
      background: '#030712', color: '#d4e4fa',
      fontFamily: "'Inter',system-ui,sans-serif",
      minHeight: '100vh', overflowX: 'hidden', position: 'relative',
    }}>
      {/* ambient glows */}
      <div style={{
        position: 'absolute', top: '-180px', right: '-120px',
        width: '620px', height: '620px', borderRadius: '50%',
        background: 'radial-gradient(circle, rgba(74,222,128,0.10), transparent 65%)',
        pointerEvents: 'none', filter: 'blur(20px)',
      }} />
      <div style={{
        position: 'absolute', top: '680px', left: '-200px',
        width: '560px', height: '560px', borderRadius: '50%',
        background: 'radial-gradient(circle, rgba(34,84,140,0.18), transparent 65%)',
        pointerEvents: 'none', filter: 'blur(20px)',
      }} />
      <Navbar />
      <Hero fps={fps} />
      <FeaturesCarousel active={active} setActive={setActive} />
      <Customize />
      <HowToUse />
      <Download />
      <Footer />
    </div>
  );
}
