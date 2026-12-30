
import { useEffect, useState } from 'react';
import { phylotree } from 'phylotree';
import { animate } from 'animejs';

function getNodeLabel(node, isLeaf, fallbackIndex) {
  const rawName =
    node?.data?.name ??
    node?.name ??
    (typeof node?.data === 'string' ? node.data : '');

  const cleaned = String(rawName || '').trim();

  if (cleaned) return cleaned;

  return isLeaf ? `leaf_${fallbackIndex}` : `anc_${fallbackIndex}`;
}

function makeStarPoints(
  cx,
  cy,
  outerRadius,
  innerRadius,
  numberOfPoints = 5
) {
  const points = [];

  for (let index = 0; index < numberOfPoints * 2; index++) {
    const angle = (index * Math.PI) / numberOfPoints - Math.PI / 2;
    const radius = index % 2 === 0 ? outerRadius : innerRadius;

    const x = cx + radius * Math.cos(angle);
    const y = cy + radius * Math.sin(angle);

    points.push(`${x},${y}`);
  }

  return points.join(' ');
}

function PhylogeneticTree({ onSelectNode }) {
  const [status, setStatus] = useState('Component mounted.');
  const [error, setError] = useState(null);

  useEffect(() => {
    let cancelled = false;
    let activeSelection = null;
    let container = null;

    const clickHandlers = [];
    const nodeRegistry = new Map();
    const elementToId = new WeakMap();

    let nodeCounter = 0;

    function allowPageScroll(event) {
      event.stopPropagation();
    }

    // Remove the previous star without hiding or removing its node.
    function restoreSelection() {
      if (!activeSelection) return;

      activeSelection.animation?.pause();
      activeSelection.polygon.remove();

      activeSelection = null;
    }

    function resolveClickedNode(target) {
      if (!target) return null;

      const host = target.closest('[data-node-id], .node') || target;

      const mappedId =
        elementToId.get(target) ||
        elementToId.get(host) ||
        host.getAttribute?.('data-node-id');

      if (mappedId && nodeRegistry.has(mappedId)) {
        return nodeRegistry.get(mappedId);
      }

      const datum = target.__data__ || host.__data__;

      if (datum) {
        const isLeaf =
          !datum.children || datum.children.length === 0;

        const name = getNodeLabel(datum, isLeaf, 'datum');

        return { id: null, name, isLeaf, raw: datum };
      }

      const textLabel = host
        .querySelector?.('text')
        ?.textContent?.trim();

      if (textLabel) {
        return {
          id: null,
          name: textLabel,
          isLeaf: true,
          raw: null,
        };
      }

      return null;
    }

    async function renderTree() {
      try {
        setStatus('Loading Newick file...');
        setError(null);

        const response = await fetch(`${import.meta.env.BASE_URL}data/tree_3.nwk`);

        if (!response.ok) {
          throw new Error(`HTTP ${response.status}`);
        }

        const newick = await response.text();

        if (cancelled) return;

        const tree = new phylotree(newick);

        container = document.querySelector(
          '#phylogenetic-tree-container'
        );

        if (!container) {
          throw new Error('Tree container was not found.');
        }

        container.replaceChildren();

        const renderResult = tree.render({
          container: '#phylogenetic-tree-container',

          // Tree dimensions.
          width: 400,
          height: 400,

          scaling: false,
          'left-right-spacing': 'fit-to-size',
          'top-bottom-spacing': 'fit-to-size',

          'align-tips': true,
          'show-labels': true,
          'internal-names': false,
          'show-scale': false,

          'draw-size-bubbles': true,
          'bubble-styler': () => 5,

          'show-menu': false,
          selectable: false,
          collapsible: false,
          reroot: false,
          brush: false,
          hide: false,

          'edge-styler': (element) => {
            element
              .style('fill', 'none')
              .style('stroke', '#64748b')
              .style('stroke-width', '4px');
          },

          'node-styler': (element, node) => {
            const isLeaf =
              !node.children || node.children.length === 0;

            const index = nodeCounter++;
            const label = getNodeLabel(node, isLeaf, index);
            const nodeId = `node_${index}`;

            const record = {
              id: nodeId,
              name: label,
              isLeaf,
              raw: node,
            };

            nodeRegistry.set(nodeId, record);

            const groupEl = element.node();

            if (groupEl) {
              elementToId.set(groupEl, nodeId);

              element
                .attr('data-node-id', nodeId)
                .attr('data-node-name', label);
            }

            const circles = element.selectAll('circle');

            circles
              .attr('data-node-id', nodeId)
              .attr('data-node-name', label)
              .attr('data-is-leaf', String(isLeaf))
              .attr('r', isLeaf ? 6 : 5)
              .style('fill', isLeaf ? '#299D83' : '#8B6BB1')
              .style('stroke', '#ffffff')
              .style('stroke-width', '1px')
              .style('cursor', 'pointer');

            circles.each(function () {
              elementToId.set(this, nodeId);
            });
          },
        });

        const renderedSvg = renderResult.show();

        if (cancelled) return;

        container.replaceChildren(renderedSvg);

        container.addEventListener('wheel', allowPageScroll, {
          capture: true,
        });

        function handleNodeClick(event) {
          event.stopPropagation();

          const circle = event.currentTarget;

          if (activeSelection?.circle === circle) return;

          restoreSelection();

          const resolved = resolveClickedNode(circle);

          const nodeName =
            resolved?.name ||
            circle.getAttribute('data-node-name')?.trim();

          console.log(
            '[PhyloTree] Selected node:',
            nodeName,
            resolved
          );

          if (!nodeName) {
            console.warn(
              '[PhyloTree] Could not identify this node.',
              circle
            );

            return;
          }

          // Update the selected organism in App.jsx.
          onSelectNode?.(nodeName);

          const cx = Number(circle.getAttribute('cx'));
          const cy = Number(circle.getAttribute('cy'));

          if (!Number.isFinite(cx) || !Number.isFinite(cy)) {
            console.warn(
              '[PhyloTree] Invalid circle coordinates.',
              circle
            );

            return;
          }

          // Create the star in the SAME SVG group as the circle.
          const polygon = document.createElementNS(
            'http://www.w3.org/2000/svg',
            'polygon'
          );

          polygon.setAttribute(
            'points',
            makeStarPoints(cx, cy, 15, 7)
          );

          polygon.setAttribute('fill', '#F4B942');
          polygon.setAttribute('stroke', '#D99516');
          polygon.setAttribute('stroke-width', '1.5');
          polygon.setAttribute('stroke-linejoin', 'round');

          polygon.style.transformBox = 'fill-box';
          polygon.style.transformOrigin = 'center';
          polygon.style.pointerEvents = 'none';

          // The circle and star now share the same coordinate system.
          circle.parentElement.appendChild(polygon);

          // Keep the original circle visible underneath the star.
          const animation = animate(polygon, {
            scale: [0.2, 1.15, 1],
            rotate: [0, 18, 0],
            opacity: [0, 1],
            duration: 550,
            ease: 'outElastic(1, .6)',
          });

          activeSelection = {
            circle,
            polygon,
            animation,
          };
        }

        const nodeCircles = renderedSvg.querySelectorAll('circle');

        nodeCircles.forEach((circle) => {
          circle.addEventListener('click', handleNodeClick);

          clickHandlers.push({
            circle,
            handleNodeClick,
          });
        });

        console.log(
          '[PhyloTree] Interactive nodes:',
          nodeCircles.length
        );

        setStatus('Tree rendered successfully!');
      } catch (err) {
        if (cancelled) return;

        console.error('[PhyloTree] Rendering failed:', err);

        setError(String(err.stack || err));
        setStatus('Rendering failed.');
      }
    }

    renderTree();

    return () => {
      cancelled = true;

      clickHandlers.forEach(({ circle, handleNodeClick }) => {
        circle.removeEventListener('click', handleNodeClick);
      });

      container?.removeEventListener(
        'wheel',
        allowPageScroll,
        true
      );

      restoreSelection();
    };
  }, [onSelectNode]);

  return (
    <section>
      <p>
        <strong>Click on any node you want to select:</strong>
      </p>

      {error && (
        <pre
          style={{
            color: 'red',
            whiteSpace: 'pre-wrap',
          }}
        >
          {error}
        </pre>
      )}

      <div id="phylogenetic-tree-container">
        Tree container is mounted.
      </div>
    </section>
  );
}

export default PhylogeneticTree;


