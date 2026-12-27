
import { useEffect, useRef } from 'react';
import { animate } from 'animejs';

import {
  BarChart,
  Bar,
  CartesianGrid,
  XAxis,
  YAxis,
  Tooltip,
  ResponsiveContainer,
  Cell,
} from 'recharts';

function renderBarTooltip({ active, payload, label }) {
  if (!active || !payload || payload.length === 0) {
    return null;
  }

  const genomeCount = payload[0].value;

  return (
    <div
      style={{
        backgroundColor: '#ffffff',
        border: '1px solid #d0d7de',
        borderRadius: '6px',
        padding: '0.5rem 0.75rem',
        boxShadow: '0 4px 12px rgba(0, 0, 0, 0.08)',
        color: '#1f2328',
      }}
    >
      <div style={{ fontSize: '0.85rem', marginBottom: '0.25rem' }}>
        Window size: <strong>{label}</strong>
      </div>

      <div
        style={{
          display: 'flex',
          alignItems: 'baseline',
          gap: '0.4rem',
          fontSize: '0.85rem',
        }}
      >
        <span>Constituent genomes:</span>
        <span style={{ fontSize: '1.15rem', fontWeight: 700 }}>
          {genomeCount}
        </span>
      </div>
    </div>
  );
}

function OrganismChart({
  organism,
  results,
  selectedWindowSize,
  onSelectWindowSize,
}) {
  const panelRef = useRef(null);

  function handleBarClick(data) {
    if (data && data.payload) {
      onSelectWindowSize(data.payload.window_size);
    }
  }

  useEffect(() => {
  if (!panelRef.current) return;

  animate(panelRef.current, {
    opacity: [0, 1],
    translateY: [12, 0],
    duration: 350,
    ease: 'outQuad',
  });
}, [organism]);

  return (
    <article ref={panelRef}>
      <h3
        style={{
          fontSize: '1.4rem',
          marginTop: 0,
          marginBottom: '0.75rem',
          fontWeight: 600,
        }}
      >
        {organism}
      </h3>

      <ResponsiveContainer width="100%" height={260}>
        <BarChart
          data={results}
          margin={{ top: 10, right: 20, bottom: 16, left: 20 }}
        >
          <CartesianGrid strokeDasharray="3 3" />

          <XAxis
            dataKey="window_size"
            label={{
              value: 'Window size',
              position: 'insideBottom',
              offset: -8,
            }}
          />

          <YAxis
            allowDecimals={false}
            label={{
              value: 'Number of genomes',
              angle: -90,
              position: 'insideLeft',
              offset: -5,
              style: { textAnchor: 'middle' },
            }}
          />

          <Tooltip content={renderBarTooltip} />

          <Bar
            dataKey="number_of_genomes"
            cursor="pointer"
            onClick={handleBarClick}
          >
            {results.map((result) => (
              <Cell
                key={result.window_size}
                fill={
                  result.window_size === selectedWindowSize
                    ? '#482173'
                    : '#299D83'
                }
              />
            ))}
          </Bar>
        </BarChart>
      </ResponsiveContainer>

      {selectedWindowSize !== null && (
        <div>
          <p>
            Selected window size: <strong>{selectedWindowSize}</strong>
          </p>
        </div>
      )}
    </article>
  );
}

export default OrganismChart;
