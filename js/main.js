/**
 * Khushman Gill — Portfolio Interactive Controller (Editorial Edition)
 * Inspired by brutalist-luxury typography, interactive star-border physics,
 * fullscreen curtain navigation, and dynamic case study views.
 */

document.addEventListener('DOMContentLoaded', () => {

  // ==========================================
  // 0. LENIS LUXURY SMOOTH SCROLL (MANAN RAJKHOWA EXACT ENGINE)
  // Options: duration: 1.2, wheelMultiplier: 0.9, syncTouch: true, expoOut easing
  // ==========================================
  let lenis = null;
  let lenisRafId = null;
  try {
    if (typeof Lenis !== 'undefined') {
      window.lenis = lenis = new Lenis({
        duration: 0.8,
        wheelMultiplier: 1.0,
        easing: (t) => Math.min(1, 1.001 - Math.pow(2, -10 * t)),
        syncTouch: false,
        autoRaf: false
      });

      let isPageFrozen = false;
      const isPageInactive = () => document.hidden || isPageFrozen;

      const raf = (time) => {
        if (isPageInactive()) {
          lenisRafId = null;
          return;
        }
        lenis.raf(time);
        lenisRafId = requestAnimationFrame(raf);
      };

      const startLenisRaf = () => {
        if (lenisRafId === null && !isPageInactive()) {
          lenisRafId = requestAnimationFrame(raf);
        }
      };

      const stopLenisRaf = () => {
        if (lenisRafId !== null) {
          cancelAnimationFrame(lenisRafId);
          lenisRafId = null;
        }
      };

      startLenisRaf();
      document.addEventListener('visibilitychange', () => {
        if (document.hidden) {
          stopLenisRaf();
        } else {
          isPageFrozen = false;
          startLenisRaf();
        }
      });
      window.addEventListener('pagehide', () => {
        isPageFrozen = true;
        stopLenisRaf();
      });
      window.addEventListener('pageshow', () => {
        isPageFrozen = false;
        startLenisRaf();
      });
      document.addEventListener('freeze', () => {
        isPageFrozen = true;
        stopLenisRaf();
      });
      document.addEventListener('resume', () => {
        isPageFrozen = false;
        startLenisRaf();
      });
    }
  } catch (e) {
    console.warn('Lenis failed to load, falling back to native scroll:', e);
  }

  // Smooth anchor links with Lenis
  document.querySelectorAll('a[href^="#"]').forEach(anchor => {
    anchor.addEventListener('click', (e) => {
      const targetId = anchor.getAttribute('href');
      if (targetId && targetId !== '#') {
        const targetEl = document.querySelector(targetId);
        if (targetEl) {
          e.preventDefault();
          if (lenis) {
            lenis.scrollTo(targetEl, { offset: 0, duration: 1.4 });
          } else {
            targetEl.scrollIntoView({ behavior: 'smooth' });
          }
        }
      }
    });
  });

  // ==========================================
  // 1. FULLSCREEN CURTAIN MENU
  // ==========================================
  const menuBtn = document.getElementById('menu-toggle');
  const menuCloseBtn = document.getElementById('menu-close');
  const fullscreenMenu = document.getElementById('fullscreen-menu');
  const menuLinks = document.querySelectorAll('.menu-link-item');

  const openMenu = () => {
    if (fullscreenMenu) {
      fullscreenMenu.classList.add('open');
      if (menuBtn) {
        menuBtn.classList.add('is-active');
        menuBtn.setAttribute('aria-label', 'Close menu');
      }
      document.body.style.overflow = 'hidden';
      if (lenis) lenis.stop();
    }
  };

  const closeMenu = () => {
    if (fullscreenMenu) {
      fullscreenMenu.classList.remove('open');
      if (menuBtn) {
        menuBtn.classList.remove('is-active');
        menuBtn.setAttribute('aria-label', 'Open menu');
      }
      document.body.style.overflow = '';
      if (lenis) lenis.start();
    }
  };

  const toggleMenu = () => {
    if (fullscreenMenu && fullscreenMenu.classList.contains('open')) {
      closeMenu();
    } else {
      openMenu();
    }
  };

  if (menuBtn) menuBtn.addEventListener('click', toggleMenu);
  if (menuCloseBtn) menuCloseBtn.addEventListener('click', closeMenu);

  menuLinks.forEach(link => {
    link.addEventListener('click', () => {
      closeMenu();
    });
  });

  // Global smooth scroll for internal anchors via Lenis
  document.querySelectorAll('a[href^="#"]').forEach(anchor => {
    anchor.addEventListener('click', (e) => {
      const targetId = anchor.getAttribute('href');
      if (!targetId || targetId === '#') return;
      const targetEl = document.querySelector(targetId);
      if (targetEl) {
        e.preventDefault();
        closeMenu();
        if (lenis) {
          lenis.scrollTo(targetEl, { offset: 0, duration: 1.2 });
        } else {
          targetEl.scrollIntoView({ behavior: 'smooth' });
        }
      }
    });
  });

  // ESC to close menu or modal
  document.addEventListener('keydown', (e) => {
    if (e.key === 'Escape') {
      closeMenu();
      closeModal();
    }
  });


  // ==========================================
  // 2. STATS COUNT-UP ANIMATION
  // ==========================================
  const statNumbers = document.querySelectorAll('.stat-number');
  let statsAnimated = false;

  const animateStats = () => {
    if (statsAnimated) return;
    statsAnimated = true;

    statNumbers.forEach(el => {
      const target = parseFloat(el.getAttribute('data-target'));
      const decimals = parseInt(el.getAttribute('data-decimals') || '0', 10);
      const suffix = el.getAttribute('data-suffix') || '';
      const duration = 1800;
      const startTime = performance.now();

      const updateCount = (currentTime) => {
        const elapsed = currentTime - startTime;
        const progress = Math.min(elapsed / duration, 1);
        const easeOutQuad = 1 - (1 - progress) * (1 - progress);
        const currentVal = target * easeOutQuad;

        el.textContent = currentVal.toFixed(decimals) + suffix;

        if (progress < 1) {
          requestAnimationFrame(updateCount);
        } else {
          el.textContent = target.toFixed(decimals) + suffix;
        }
      };

      requestAnimationFrame(updateCount);
    });
  };

  const statsSection = document.getElementById('philosophy');
  if (statsSection) {
    const statsObserver = new IntersectionObserver((entries) => {
      entries.forEach(entry => {
        if (entry.isIntersecting) {
          animateStats();
        }
      });
    }, { threshold: 0.25 });
    statsObserver.observe(statsSection);
  }


  // ==========================================
  // 4. SCROLL REVEAL OBSERVER
  // ==========================================
  const reveals = document.querySelectorAll('.reveal');
  const revealObserver = new IntersectionObserver((entries) => {
    entries.forEach(entry => {
      if (entry.isIntersecting) {
        entry.target.classList.add('active');
      }
    });
  }, { threshold: 0.1 });

  reveals.forEach(el => revealObserver.observe(el));


  // ==========================================
  // 5. CASE STUDY DATA & MODAL CONTROLLER
  // ==========================================
  const projectDetails = {
    supreme: {
      title: 'Supreme Infosys',
      subtitle: 'A website helping customers explore computer products and services.',
      badge: '● Live Website',
      date: '2026',
      link: 'https://lallycomputers.vercel.app/',
      linkText: 'Visit Live Website ↗',
      body: `
        <p><strong>Overview:</strong> A website helping customers explore computer products and services.</p>
        <p class="pt-2"><strong>Design &amp; Development:</strong></p>
        <ul class="list-disc pl-5 space-y-1.5 text-[#595F5B]">
          <li>Designed clear pages and organized product listings.</li>
          <li>Built layouts that adapt to different screen sizes.</li>
        </ul>
        <p class="pt-2"><strong>Key Highlights:</strong></p>
        <ul class="list-disc pl-5 space-y-1.5 text-[#595F5B]">
          <li>Easy-to-browse product categories.</li>
          <li>Clear hardware specifications.</li>
          <li>Simple navigation and contact options.</li>
          <li>Works across mobile, tablet, and desktop.</li>
        </ul>
      `,
      chips: ['Next.js', 'React', 'Tailwind CSS', 'Vercel']
    },
    branding: {
      title: 'Personal Portfolio',
      subtitle: 'A personal website presenting my work, skills, and interests.',
      badge: '● Personal Project',
      date: '2026',
      link: 'https://github.com/khush-debug/khushgill',
      linkText: 'View Portfolio Source ↗',
      body: `
        <p><strong>Overview:</strong> A personal website presenting my work, skills, and interests.</p>
        <p class="pt-2"><strong>Design Direction:</strong></p>
        <ul class="list-disc pl-5 space-y-1.5 text-[#595F5B]">
          <li>Clean layouts with bold headings.</li>
          <li>Consistent colours and subtle movement.</li>
        </ul>
        <p class="pt-2"><strong>Key Features:</strong></p>
        <ul class="list-disc pl-5 space-y-1.5 text-[#595F5B]">
          <li>Selected projects with short case studies.</li>
          <li>Interactive project cards and scrolling effects.</li>
          <li>Layouts that adapt to different devices.</li>
          <li>Easy access to my work and contact details.</li>
        </ul>
      `,
      chips: ['Website Design & Development', 'Branding', 'Interactive Animations']
    },
    ai: {
      title: 'Slyphe — Brand Identity & Strategy',
      subtitle: 'Help businesses build a clear and recognizable identity.',
      badge: '● Brand Strategy',
      date: '2026',
      link: 'https://slyphe.vercel.app/',
      linkText: 'Visit Slyphe Live ↗',
      body: `
        <p><strong>Overview:</strong> Help businesses build a clear and recognizable identity.</p>
        <p class="pt-2"><strong>Strategic Approach:</strong></p>
        <ul class="list-disc pl-5 space-y-1.5 text-[#595F5B]">
          <li>Understand the business and its audience.</li>
          <li>Create a visual style that supports its goals.</li>
          <li>Keep the brand consistent across its online presence.</li>
        </ul>
        <p class="pt-2"><strong>Key Deliverables:</strong></p>
        <ul class="list-disc pl-5 space-y-1.5 text-[#595F5B]">
          <li>Brand colours and fonts.</li>
          <li>A consistent visual style.</li>
          <li>Clear design guidelines.</li>
          <li>Direction for website design and presentation.</li>
        </ul>
      `,
      chips: ['Brand Planning', 'Visual Design', 'Website Direction', 'Design Guidelines']
    },
    graphic: {
      title: 'Graphic Design',
      subtitle: 'Creative visual design, marketing collateral, social media assets, and digital artwork.',
      badge: '● Visual Arts',
      date: '2026',
      link: 'https://www.instagram.com/kggills',
      linkText: 'View Visuals on Instagram ↗',
      body: `
        <p><strong>Overview:</strong> Creative visual design, marketing collateral, social media assets, and digital artwork crafted with strong attention to typography, layout, and visual hierarchy.</p>
        <p class="pt-2"><strong>Design Approach:</strong></p>
        <ul class="list-disc pl-5 space-y-1.5 text-[#595F5B]">
          <li>Strong composition, contrast, and typographic hierarchy.</li>
          <li>Custom visual assets tailored to brand voice and audience.</li>
          <li>Consistent colour harmony across print and digital formats.</li>
          <li>Export-ready production files for web, social, and print.</li>
        </ul>
        <p class="pt-2"><strong>Key Deliverables:</strong></p>
        <ul class="list-disc pl-5 space-y-1.5 text-[#595F5B]">
          <li>Digital artwork and bespoke illustrations.</li>
          <li>Promotional posters, banners, and campaign collateral.</li>
          <li>Social media visuals and content templates.</li>
          <li>Typography-led editorial layouts and art direction.</li>
        </ul>
      `,
      chips: ['Digital Art', 'Marketing Collateral', 'Typography', 'Visual Hierarchy']
    }
  };

  // Alias folder keys (`portfolio`, `brand`, `collab`) to match HTML `data-open-case-study` attributes
  projectDetails.portfolio = projectDetails.branding;
  projectDetails.brand = projectDetails.ai;
  projectDetails.collab = projectDetails.graphic;

  const modal = document.getElementById('project-modal');
  const modalCloseBtn = document.getElementById('modal-close-btn');
  const modalDismissBtn = document.getElementById('modal-dismiss-btn');
  const modalTitle = document.getElementById('modal-title');
  const modalSubtitle = document.getElementById('modal-subtitle');
  const modalBadge = document.getElementById('modal-badge');
  const modalDate = document.getElementById('modal-date');
  const modalBody = document.getElementById('modal-body');
  const modalChips = document.getElementById('modal-chips');
  const modalLinkBtn = document.getElementById('modal-link-btn');

  const openModal = (projectKey) => {
    const data = projectDetails[projectKey];
    if (!data || !modal) return;

    modalTitle.textContent = data.title;
    modalSubtitle.textContent = data.subtitle;
    modalBadge.textContent = data.badge;
    modalDate.textContent = data.date;
    modalBody.innerHTML = data.body;

    modalChips.innerHTML = '';
    data.chips.forEach(chip => {
      const span = document.createElement('span');
      span.className = 'px-2.5 py-1 rounded-full text-xs font-mono bg-[#F0EFEB] text-[#202522] border border-[#DADDD7]';
      span.textContent = chip;
      modalChips.appendChild(span);
    });

    modalLinkBtn.href = data.link;
    modalLinkBtn.innerHTML = `<span>${data.linkText}</span>`;

    modal.classList.remove('hidden');
    modal.classList.add('flex');
    document.body.style.overflow = 'hidden';
    if (lenis) lenis.stop();
  };

  const closeModal = () => {
    if (!modal) return;
    modal.classList.add('hidden');
    modal.classList.remove('flex');
    document.body.style.overflow = '';
    if (lenis) lenis.start();
  };

  document.addEventListener('click', (e) => {
    const btn = e.target.closest('[data-open-case-study]');
    if (!btn) return;
    e.preventDefault();
    e.stopPropagation();
    const projectKey = btn.getAttribute('data-open-case-study');
    if (projectKey) openModal(projectKey);
  });

  if (modalCloseBtn) modalCloseBtn.addEventListener('click', closeModal);
  if (modalDismissBtn) modalDismissBtn.addEventListener('click', closeModal);
  if (modal) {
    modal.addEventListener('click', (e) => {
      if (e.target === modal) closeModal();
    });
  }


  // ==========================================
  // 6. 1-CLICK EMAIL COPY WITH TOAST
  // ==========================================
  const toast = document.getElementById('toast');
  const toastText = document.getElementById('toast-text');

  const showToast = (message) => {
    if (!toast || !toastText) return;
    toastText.textContent = message;
    toast.classList.add('show');
    setTimeout(() => {
      toast.classList.remove('show');
    }, 2800);
  };

  document.querySelectorAll('[data-copy-email]').forEach(btn => {
    btn.addEventListener('click', (e) => {
      e.preventDefault();
      const email = 'kgill3662@gmail.com';
      navigator.clipboard.writeText(email).then(() => {
        showToast('Copied kgill3662@gmail.com to clipboard!');
      }).catch(() => {
        window.location.href = `mailto:${email}`;
      });
    });
  });


  // ==========================================
  // 6. CONTACT FORM HANDLER (REAL EMAIL DELIVERY)
  // Powered by FormSubmit.co -> kgill3662@gmail.com
  // ==========================================
  const contactForm = document.getElementById('contact-form');
  const formSuccess = document.getElementById('form-success');

  if (contactForm) {
    contactForm.addEventListener('submit', async (e) => {
      e.preventDefault();
      const submitBtn = contactForm.querySelector('button[type="submit"]');
      const firstName = document.getElementById('firstName')?.value || '';
      const lastName = document.getElementById('lastName')?.value || '';
      const email = document.getElementById('email')?.value || '';
      const subject = document.getElementById('subject')?.value || 'New Portfolio Inquiry';
      const message = document.getElementById('message')?.value || '';

      if (submitBtn) {
        submitBtn.disabled = true;
        submitBtn.innerHTML = '<span>Sending Message...</span>';
      }

      try {
        const response = await fetch('https://formsubmit.co/ajax/kgill3662@gmail.com', {
          method: 'POST',
          headers: {
            'Content-Type': 'application/json',
            'Accept': 'application/json'
          },
          body: JSON.stringify({
            _subject: `Portfolio Inquiry: ${subject} (${firstName} ${lastName})`,
            _captcha: 'false',
            _template: 'table',
            _replyto: email,
            name: `${firstName} ${lastName}`.trim(),
            email: email,
            subject: subject,
            message: message
          })
        });

        const data = await response.json();

        if (response.ok && (data.success === 'true' || data.success === true)) {
          if (formSuccess) {
            formSuccess.textContent = '✓ Message dispatched successfully. Khushman will be in touch soon.';
            formSuccess.classList.remove('hidden', 'text-amber-600', 'text-red-500');
            formSuccess.classList.add('text-[#176B5B]');
          }
          contactForm.reset();
          if (submitBtn) {
            submitBtn.disabled = false;
            submitBtn.innerHTML = '<span>Message Sent Successfully ✓</span>';
          }
        } else if (data.message && data.message.includes('Activation')) {
          if (formSuccess) {
            formSuccess.textContent = '✓ Form submitted! Please click "Activate Form" in your email (kgill3662@gmail.com) to complete setup.';
            formSuccess.classList.remove('hidden', 'text-[#176B5B]', 'text-red-500');
            formSuccess.classList.add('text-amber-600');
          }
          contactForm.reset();
          if (submitBtn) {
            submitBtn.disabled = false;
            submitBtn.innerHTML = '<span>Form Activation Sent ✓</span>';
          }
        } else {
          throw new Error(data.message || 'Submission failed');
        }
      } catch (err) {
        console.warn('Form submission fallback:', err);
        if (formSuccess) {
          formSuccess.textContent = 'Notice: opening your email client to send message directly...';
          formSuccess.classList.remove('hidden', 'text-[#176B5B]');
          formSuccess.classList.add('text-amber-600');
        }
        const mailtoUrl = `mailto:kgill3662@gmail.com?subject=${encodeURIComponent(subject)}&body=${encodeURIComponent(`From: ${firstName} ${lastName} (${email})\n\n${message}`)}`;
        window.location.href = mailtoUrl;
        if (submitBtn) {
          submitBtn.disabled = false;
          submitBtn.innerHTML = '<span>Send Message →</span>';
        }
      }

      setTimeout(() => {
        if (submitBtn) submitBtn.innerHTML = '<span>Send Message →</span>';
        if (formSuccess) formSuccess.classList.add('hidden');
      }, 7000);
    });
  }

  // ==========================================
  // 7B. VIEWPORT ANIMATION PAUSE CONTROLLER
  // Pauses CSS keyframe animations and frees GPU layers when sections/pages are swiped away or tab is hidden
  // ==========================================
  let isPageSwipedAway = false;

  function initViewportAnimationManager() {
    const syncPageVisibility = (hiddenOverride) => {
      if (typeof hiddenOverride === 'boolean') {
        isPageSwipedAway = hiddenOverride;
      }
      const isHidden = document.hidden || isPageSwipedAway;
      document.documentElement.classList.toggle('is-page-hidden', isHidden);
    };

    syncPageVisibility(false);
    document.addEventListener('visibilitychange', () => {
      if (!document.hidden) isPageSwipedAway = false;
      syncPageVisibility();
    });
    window.addEventListener('pagehide', () => syncPageVisibility(true));
    window.addEventListener('pageshow', () => syncPageVisibility(false));
    document.addEventListener('freeze', () => syncPageVisibility(true));
    document.addEventListener('resume', () => syncPageVisibility(false));

    if (typeof IntersectionObserver === 'undefined') return;

    const targets = document.querySelectorAll('section, footer, #footer-reveal-wrapper, .marquee-selected-works, .cta-stamp-btn, [class*="animate-"]');
    const animObserver = new IntersectionObserver((entries) => {
      entries.forEach((entry) => {
        entry.target.classList.toggle('is-offscreen', !entry.isIntersecting);
      });
    }, { rootMargin: '0px', threshold: 0 });

    targets.forEach((el) => animObserver.observe(el));
  }
  initViewportAnimationManager();

  // ==========================================
  // 8. FOOTER HEAD-TO-TOE ANIMATION (KHUSHMAN)
  // Exact Framer Motion Replica from mananrajkhowa.vercel.app:
  // - Outer wrapper scroll progress (["start end", "end end"])
  // - footerY: translateY("-50%" -> "0%")
  // - footerScale: 0.8 -> 1.0
  // - footerOpacity: 0.0 -> 1.0
  // ==========================================
  const footerRevealWrapper = document.getElementById('footer-reveal-wrapper');
  const footerParallax = document.getElementById('footer-parallax');
  const footerBigNameBox = document.getElementById('footer-big-name-box');
  const footerMetaGrid = document.getElementById('footer-meta-grid');

  let updateFooterTransform = null;
  let isFooterVisible = false;
  if (footerRevealWrapper && footerParallax && footerBigNameBox) {
    updateFooterTransform = (m) => {
      const rect = footerRevealWrapper.getBoundingClientRect();
      const windowHeight = window.innerHeight;
      const total = footerRevealWrapper.offsetHeight || windowHeight;
      const current = windowHeight - rect.top;
      const progress = Math.min(Math.max(current / total, 0), 1);

      // Parallax translation: -50% to 0%
      const translateY = -50 + (progress * 50);
      footerParallax.style.transform = `translate3d(0, ${translateY.toFixed(3)}%, 0)`;

      // Scale: 0.8 to 1.0, Opacity: 0 to 1.0
      const scale = 0.8 + (progress * 0.2);
      const opacity = progress;

      footerBigNameBox.style.transform = `scale(${scale.toFixed(4)})`;
      footerBigNameBox.style.opacity = `${opacity.toFixed(4)}`;

      // Top metadata grid staggered entrance
      if (footerMetaGrid) {
        if (progress > 0.15) {
          footerMetaGrid.style.opacity = '1';
          footerMetaGrid.style.transform = 'translate3d(0, 0px, 0)';
          footerMetaGrid.style.transition = 'opacity 0.6s cubic-bezier(0.22, 1, 0.36, 1), transform 0.6s cubic-bezier(0.22, 1, 0.36, 1)';
        } else {
          footerMetaGrid.style.opacity = '0';
          footerMetaGrid.style.transform = 'translate3d(0, 15px, 0)';
        }
      }
    };

    if (typeof IntersectionObserver !== 'undefined') {
      const footerObserver = new IntersectionObserver((entries) => {
        entries.forEach((entry) => {
          isFooterVisible = entry.isIntersecting;
          if (isFooterVisible) {
            const sy = (lenis && typeof lenis.scroll === 'number') ? lenis.scroll : window.scrollY;
            updateFooterTransform(sy);
          }
        });
      }, { rootMargin: '120px 0px', threshold: 0 });
      footerObserver.observe(footerRevealWrapper);
    } else {
      isFooterVisible = true;
    }

    window.addEventListener('resize', () => {
      if (!isFooterVisible) return;
      const sy = (lenis && typeof lenis.scroll === 'number') ? lenis.scroll : window.scrollY;
      updateFooterTransform(sy);
    }, { passive: true });
    updateFooterTransform(0);
  }

  // ==========================================
  // 9. MODULAR CASE STUDY MODAL TRIGGERS & FOOTER SCROLL
  // Note: 3D Scroll Stacking and Kinetic Wheel are now modularized
  // into components/scroll-stack/ and components/kinetic-wheel/
  // ==========================================
  const projectKeys = ['supreme', 'branding', 'ai', 'creative'];
  document.querySelectorAll('.scroll-stack-card').forEach((card, idx) => {
    card.addEventListener('click', (e) => {
      if (e.target.closest('a') || e.target.closest('button')) return;
      openModal(projectKeys[idx]);
    });
  });

  // Footer animation scroll driver (runs only when footer is in view)
  if (typeof updateFooterTransform === 'function') {
    let footerTicking = false;
    const handleFooterScroll = (customY) => {
      if (!isFooterVisible || document.hidden || isPageSwipedAway) return;
      if (!footerTicking) {
        requestAnimationFrame(() => {
          const sy = typeof customY === 'number' ? customY : window.scrollY;
          updateFooterTransform(sy);
          footerTicking = false;
        });
        footerTicking = true;
      }
    };
    window.addEventListener('scroll', () => handleFooterScroll(window.scrollY), { passive: true });
    if (lenis) {
      lenis.on('scroll', (e) => {
        const sy = typeof e.scroll === 'number' ? e.scroll : window.scrollY;
        handleFooterScroll(sy);
      });
    }
  }

  // ==========================================
  // 10. INTERACTIVE 3D MACBOOK SHOWCASE CONTROLLER
  // Springs smoothly on hover (repixelx.com scale + rotate) + live cursor 3D tilt & sheen
  // ==========================================
  function initInteractiveMacbooks() {
    const cards = document.querySelectorAll('[data-macbook-card]');
    if (!cards.length) return;

    const prefersReducedMotion = window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    if (prefersReducedMotion) return;

    cards.forEach((card) => {
      const target = card.querySelector('[data-macbook-target]');
      const glare = card.querySelector('.macbook-glare');
      if (!target) return;

      const tiltDir = parseFloat(card.getAttribute('data-tilt-dir') || '1');
      let hovered = false;
      let rafId = null;

      // Animated current vs target state (repixelx.com rotate: 3deg, scale: 1.1 + subtle 3D cursor tilt)
      const cur = { rx: 0, ry: 0, rz: 0, scale: 1, tx: 0, ty: 0, gx: 50, gy: 40 };
      const dst = { rx: 0, ry: 0, rz: 0, scale: 1, tx: 0, ty: 0, gx: 50, gy: 40 };

      const tick = () => {
        if (document.hidden || isPageSwipedAway) {
          rafId = null;
          return;
        }

        const ease = hovered ? 0.14 : 0.11;
        cur.rx += (dst.rx - cur.rx) * ease;
        cur.ry += (dst.ry - cur.ry) * ease;
        cur.rz += (dst.rz - cur.rz) * ease;
        cur.scale += (dst.scale - cur.scale) * ease;
        cur.tx += (dst.tx - cur.tx) * ease;
        cur.ty += (dst.ty - cur.ty) * ease;
        cur.gx += (dst.gx - cur.gx) * ease;
        cur.gy += (dst.gy - cur.gy) * ease;

        target.style.transform = `translate3d(${cur.tx.toFixed(2)}px, ${cur.ty.toFixed(2)}px, 0) rotateX(${cur.rx.toFixed(2)}deg) rotateY(${cur.ry.toFixed(2)}deg) rotateZ(${cur.rz.toFixed(2)}deg) scale(${cur.scale.toFixed(4)})`;

        if (glare) {
          glare.style.setProperty('--glare-x', `${cur.gx.toFixed(1)}%`);
          glare.style.setProperty('--glare-y', `${cur.gy.toFixed(1)}%`);
        }

        const settled =
          !hovered &&
          Math.abs(cur.rx) < 0.02 &&
          Math.abs(cur.ry) < 0.02 &&
          Math.abs(cur.rz) < 0.02 &&
          Math.abs(cur.scale - 1) < 0.0005 &&
          Math.abs(cur.tx) < 0.05 &&
          Math.abs(cur.ty) < 0.05;

        if (settled) {
          target.style.transform = 'translate3d(0, 0, 0) rotateX(0deg) rotateY(0deg) rotateZ(0deg) scale(1)';
          rafId = null;
          return;
        }

        rafId = requestAnimationFrame(tick);
      };

      const startLoop = () => {
        if (rafId === null && !document.hidden && !isPageSwipedAway) {
          rafId = requestAnimationFrame(tick);
        }
      };

      card.addEventListener('pointerenter', (e) => {
        if (e.pointerType === 'touch') return;
        hovered = true;
        dst.scale = 1.1;
        dst.rz = 3 * tiltDir;
        startLoop();
      });

      card.addEventListener('pointermove', (e) => {
        if (e.pointerType === 'touch') return;
        hovered = true;
        const rect = card.getBoundingClientRect();
        if (!rect.width || !rect.height) return;
        const nx = ((e.clientX - rect.left) / rect.width) * 2 - 1; // -1..1
        const ny = ((e.clientY - rect.top) / rect.height) * 2 - 1; // -1..1

        dst.rx = -ny * 3.5;
        dst.ry = nx * 4.5;
        dst.rz = 3 * tiltDir + nx * 0.8;
        dst.scale = 1.1;
        dst.tx = -nx * 6;
        dst.ty = -ny * 5;
        dst.gx = 50 + nx * 38;
        dst.gy = 40 + ny * 32;
        startLoop();
      }, { passive: true });

      const resetTilt = () => {
        hovered = false;
        dst.rx = 0;
        dst.ry = 0;
        dst.rz = 0;
        dst.scale = 1;
        dst.tx = 0;
        dst.ty = 0;
        dst.gx = 50;
        dst.gy = 40;
        startLoop();
      };

      card.addEventListener('pointerleave', resetTilt);
      card.addEventListener('pointercancel', resetTilt);
    });
  }
  initInteractiveMacbooks();

  // ==========================================
  // 11. FIRST PAGE STOMP TEXT ANIMATION
  // Triggers weighty staggered stomp entrance when hero text enters viewport
  // ==========================================
  function initStompText() {
    const groups = document.querySelectorAll('[data-stomp-group]');
    if (!groups.length) return;

    if (typeof IntersectionObserver === 'undefined') {
      groups.forEach((g) => g.classList.add('is-stomped'));
      return;
    }

    const stompObserver = new IntersectionObserver((entries, observer) => {
      entries.forEach((entry) => {
        if (entry.isIntersecting) {
          entry.target.classList.add('is-stomped');
          observer.unobserve(entry.target);
        }
      });
    }, { threshold: 0.15, rootMargin: '0px 0px -24px 0px' });

    groups.forEach((g) => stompObserver.observe(g));
  }
  initStompText();

  // ==========================================
  // 12. INLINE STEPSTACK 5-STEP PROCESS DECK
  // Understand · Plan · Create · Review · Deliver
  // ==========================================
  function initStepStack() {
    const sec = document.getElementById('process-stack');
    const pane = document.getElementById('step-stack-panel');
    if (!sec || !pane) return;

    const deck = pane.querySelector('[data-deck]');
    const band = pane.querySelector('[data-band]');
    const unit = pane.querySelector('[data-unit]');
    const stepLabel = document.getElementById('active-step-label');
    if (!deck) return;

    const ITEMS = [
      { title: 'Understand', line: 'Aligning on your business goals, audience, and project direction.' },
      { title: 'Plan', line: 'Mapping out page structure, milestones, and clear delivery timelines.' },
      { title: 'Create', line: 'Designing clean layouts and building responsive interfaces.' },
      { title: 'Review', line: 'Testing across screen sizes and refining every detail with your feedback.' },
      { title: 'Deliver', line: 'Handing over production code, files, and assets ready to launch.' }
    ];

    const SEG = 16;
    const CURL = 110;
    const BOUNCE = 0.5;
    const ASPECT = 1.12;
    const clamp = (v, a = 0, b = 1) => Math.min(b, Math.max(a, v));
    const smooth = (t) => t * t * (3 - 2 * t);

    function buildCardContent(item, i) {
      const bars = ITEMS.map((_, j) => {
        const bg = j <= i ? 'var(--step-accent, #176B5B)' : 'var(--step-track, rgba(32,37,34,0.12))';
        return `<span class="h-[1.1cqw] flex-1 rounded-full" style="background: ${bg};"></span>`;
      }).join('');

      return `
        <div class="step-card-face h-full w-full bg-[var(--step-bg,#FAF9F6)] text-[var(--step-ink,#202522)]">
          <div class="flex h-full flex-col px-[8cqw] pt-[11cqw] pb-[8cqw]">
            <span class="text-[30cqw] leading-[0.78] font-light tracking-[-0.07em] text-[var(--step-accent,#176B5B)]">${String(i + 1).padStart(2, '0')}</span>
            <span class="mt-auto text-[9cqw] leading-[1.02] font-medium tracking-[-0.035em]">${item.title}</span>
            <span class="mt-[2.5cqw] text-[4.6cqw] leading-[1.35] text-[var(--step-mute,#595F5B)]">${item.line}</span>
            <span class="mt-[7cqw] flex gap-[1.6cqw]">${bars}</span>
          </div>
        </div>
      `;
    }

    function buildFaceHTML(contentHTML) {
      return `
        <div class="absolute inset-0">${contentHTML}</div>
        <div class="step-mask-overlay absolute inset-0">${contentHTML}</div>
        <span class="pointer-events-none absolute inset-0" style="background: linear-gradient(0deg, transparent 35%, #121513); opacity: var(--sh);"></span>
        <span class="pointer-events-none absolute inset-0 bg-[#121513]" style="opacity: var(--dim);"></span>
      `;
    }

    function buildStripTree(faceHTML, k) {
      const top = 1 - (k + 1) / SEG;
      const bottom = k / SEG;
      const pct = (v) => `calc(${(v * 100).toFixed(3)}% - 1px)`;
      const child = k + 1 < SEG ? buildStripTree(faceHTML, k + 1) : '';
      const bottomStyle = k === 0 ? '0' : '100%';
      const heightStyle = k === 0 ? `${100 / SEG}%` : '100%';
      const transformStyle = k === 0 ? '' : 'transform: rotateX(calc(var(--c) * 1deg));';

      return `
        <div class="absolute left-0 w-full [transform-style:preserve-3d]"
             style="bottom: ${bottomStyle}; height: ${heightStyle}; transform-origin: 50% 100%; ${transformStyle}">
          <div class="absolute left-0 w-full overflow-hidden"
               style="top: ${-(SEG - 1 - k) * 100}%; height: ${SEG * 100}%; border-radius: var(--radius); clip-path: inset(${pct(top)} 0 ${pct(bottom)} 0);">
            ${faceHTML}
          </div>
          ${child}
        </div>
      `;
    }

    ITEMS.forEach((item, i) => {
      const contentHTML = buildCardContent(item, i);
      const faceHTML = buildFaceHTML(contentHTML);
      const card = document.createElement('div');
      card.setAttribute('data-step', '');
      card.className = 'absolute top-0 left-0 will-change-transform [transform-style:preserve-3d]';
      card.style.visibility = 'hidden';
      card.style.transformOrigin = '50% 0%';
      card.innerHTML = `
        <div class="absolute inset-0 [transform-style:preserve-3d]">
          ${buildStripTree(faceHTML, 0)}
        </div>
        <div class="absolute inset-0 overflow-hidden shadow-[0_30px_60px_-30px_rgba(0,0,0,0.7)]"
             style="border-radius: var(--radius); visibility: hidden;">
          ${faceHTML}
        </div>
      `;
      deck.appendChild(card);
    });

    const els = [...pane.querySelectorAll('[data-step]')];
    const reduced = window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    const n = els.length;
    const spring = els.map(() => ({ x: reduced ? 1 : 0, v: 0 }));
    const lean = { x: 0, v: 0 };

    let raf = 0;
    let then = performance.now();
    let clock = 0;
    let P = -1;
    let lastP = 0;
    let W = 0;
    let H = 0;
    let size = { w: 0, h: 0 };
    let unitW = 1;
    let running = false;
    let visible = false;

    function layout() {
      W = pane.clientWidth;
      H = pane.clientHeight;
      const w = W < 640 ? Math.min(W * 0.72, 320) : Math.min(W * 0.25, 340, (H * 0.52) / ASPECT);
      size = { w, h: w * ASPECT };
      els.forEach((el) => {
        el.style.width = `${w}px`;
        el.style.height = `${size.h}px`;
        el.style.margin = `${-size.h / 2}px 0 0 ${-w / 2}px`;
      });
      unitW = unit ? unit.offsetWidth || 1 : 1;
      if (deck) deck.style.perspective = `${Math.max(800, W * 0.9)}px`;
    }

    function frame(now) {
      if (document.hidden || isPageSwipedAway || !visible) {
        running = false;
        return;
      }

      const dt = Math.min(0.05, (now - then) / 1000);
      then = now;
      clock += dt;

      const rect = sec.getBoundingClientRect();
      const target = reduced ? 0.86 : clamp(-rect.top / Math.max(1, rect.height - H));
      P = P < 0 ? target : P + (target - P) * (1 - Math.exp(-dt * 6));
      pane.style.setProperty('--p', P.toFixed(4));
      const speed = (P - lastP) / Math.max(dt, 1e-3);
      lastP = P;

      const FIRST = 0.07;
      const LAST = 0.9;
      const GAP = n > 1 ? (LAST - FIRST) / n : LAST - FIRST;
      const RISE = Math.min(0.1, GAP * 0.7);

      const k = 110;
      const c = 2 * Math.sqrt(k) * (1 - BOUNCE * 0.55);
      const sub = Math.ceil(dt / 0.008);

      els.forEach((_, i) => {
        const goal = reduced ? 1 : clamp((P - FIRST - i * GAP) / RISE);
        const s = spring[i];
        for (let q = 0; q < sub; q++) {
          const h = dt / sub;
          s.v += (k * (goal - s.x) - c * s.v) * h;
          s.x += s.v * h;
        }
      });

      const leanGoal = reduced ? 0 : clamp(speed * 26, -1, 1);
      for (let q = 0; q < sub; q++) {
        const h = dt / sub;
        lean.v += (40 * (leanGoal - lean.x) - 2 * Math.sqrt(40) * 0.7 * lean.v) * h;
        lean.x += lean.v * h;
      }

      let activeIdx = -1;
      els.forEach((el, i) => {
        const x = clamp(spring[i].x, -0.1, 1.15);
        const up = clamp(x);
        if (x <= 0.001 && !reduced) {
          el.style.visibility = 'hidden';
          return;
        }
        el.style.visibility = 'visible';
        if (up > 0.25) activeIdx = i;

        let over = 0;
        for (let j = i + 1; j < n; j++) over += clamp(spring[j].x);
        const back = over;
        const rest = up * (1 - Math.min(1, back));

        const sway = Math.sin(clock * 0.8 + i * 1.7);
        const y = (1 - x) * (H / 2 + size.h * 0.95) - back * size.h * 0.075 + sway * 3 * rest;
        const z = Math.sin(Math.PI * up) * 60;
        const rx = 12 * (1 - up) + lean.x * 8 * up;
        const rz = (i % 2 ? 1 : -1) * 7 * Math.pow(1 - up, 1.5) + Math.sin(clock * 0.6 + i * 1.3) * 0.8 * rest;
        const scale = 1 - back * 0.05;
        el.style.transform = `translate3d(0, ${y.toFixed(1)}px, ${z.toFixed(1)}px) rotateX(${rx.toFixed(2)}deg) rotateZ(${rz.toFixed(2)}deg) scale(${scale.toFixed(4)})`;

        const bend = reduced ? 0 : CURL * Math.pow(1 - up, 1.4);
        el.style.setProperty('--c', (bend / (SEG - 1)).toFixed(3));
        const flat = bend < 0.3;
        el.children[0].style.visibility = flat ? 'hidden' : '';
        el.children[1].style.visibility = flat ? '' : 'hidden';
        el.style.setProperty('--sh', Math.min(0.55, bend / 160).toFixed(3));
        el.style.setProperty('--dim', Math.min(0.45, back * 0.12).toFixed(3));
        el.style.setProperty('--fill', (reduced ? 0 : 1 - smooth(clamp((x - 0.45) / 0.5))).toFixed(3));
      });

      if (stepLabel) {
        stepLabel.textContent = activeIdx >= 0
          ? `0${activeIdx + 1} / ${ITEMS[activeIdx].title}`
          : 'Scroll to Reveal';
      }

      if (band) {
        const bx = -(((P * W * 2.4 + clock * 24) % unitW) + unitW);
        band.style.transform = `translate3d(${bx.toFixed(1)}px, 0, 0)`;
      }

      if (visible && !reduced && !document.hidden && !isPageSwipedAway) {
        raf = requestAnimationFrame(frame);
      } else {
        running = false;
      }
    }

    function wake() {
      if (running || !visible || document.hidden || isPageSwipedAway) return;
      running = true;
      then = performance.now();
      raf = requestAnimationFrame(frame);
    }

    if (typeof IntersectionObserver !== 'undefined') {
      const io = new IntersectionObserver(([e]) => {
        visible = e.isIntersecting;
        wake();
      }, { rootMargin: '100px' });
      io.observe(sec);
    } else {
      visible = true;
    }

    layout();
    if (typeof ResizeObserver !== 'undefined') {
      const ro = new ResizeObserver(() => {
        layout();
        wake();
      });
      ro.observe(pane);
    }

    if (document.fonts && document.fonts.ready) {
      document.fonts.ready.then(() => {
        layout();
        wake();
      });
    }
    document.addEventListener('visibilitychange', () => {
      if (!document.hidden) wake();
    });
    wake();
  }
  initStepStack();

  // ==========================================
  // 13. SCROLL FILL HEADLINE & FLOATING OBJECTS
  // Word-by-word opacity fill + drifting/rotating objects on scroll
  // ==========================================
  function initScrollFillHeadline() {
    const sec = document.getElementById('scroll-fill-headline');
    if (!sec) return;

    const words = [...sec.querySelectorAll('[data-sf-word]')];
    const floaters = [...sec.querySelectorAll('[data-sf-floater]')];
    const total = words.length;
    const reduced = window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)').matches;

    if (reduced) {
      words.forEach((w) => {
        w.style.color = 'rgba(32, 37, 34, 1)';
      });
      return;
    }

    const clamp = (v, a = 0, b = 1) => Math.min(b, Math.max(a, v));
    let isVisible = false;
    let ticking = false;

    const update = () => {
      ticking = false;
      if (document.hidden || isPageSwipedAway) return;

      const rect = sec.getBoundingClientRect();
      const vh = window.innerHeight || 1;
      // Offset equivalent to ["start 80%", "end 45%"]
      const startTop = vh * 0.8;
      const endTop = vh * 0.45 - rect.height;
      const progress = clamp((startTop - rect.top) / Math.max(1, startTop - endTop));

      words.forEach((w, k) => {
        const start = k / total;
        const end = (k + 1.5) / total;
        const t = clamp((progress - start) / Math.max(0.001, end - start));
        const alpha = 0.16 + t * (1 - 0.16);
        w.style.color = `rgba(32, 37, 34, ${alpha.toFixed(3)})`;
      });

      floaters.forEach((img) => {
        const [d0, d1] = (img.getAttribute('data-drift') || '0,0').split(',').map(Number);
        const [r0, r1] = (img.getAttribute('data-rotate') || '0,0').split(',').map(Number);
        const y = d0 + progress * (d1 - d0);
        const rot = r0 + progress * (r1 - r0);
        img.style.transform = `translate3d(0, ${y.toFixed(1)}px, 0) rotate(${rot.toFixed(2)}deg)`;
      });
    };

    const requestUpdate = () => {
      if (!isVisible || ticking || document.hidden || isPageSwipedAway) return;
      ticking = true;
      requestAnimationFrame(update);
    };

    if (typeof IntersectionObserver !== 'undefined') {
      const io = new IntersectionObserver(([entry]) => {
        isVisible = entry.isIntersecting;
        if (isVisible) update();
      }, { rootMargin: '120px 0px' });
      io.observe(sec);
    } else {
      isVisible = true;
    }

    window.addEventListener('scroll', requestUpdate, { passive: true });
    if (lenis) {
      lenis.on('scroll', requestUpdate);
    }
    window.addEventListener('resize', () => {
      if (isVisible) update();
    }, { passive: true });
    update();
  }
  initScrollFillHeadline();

});
