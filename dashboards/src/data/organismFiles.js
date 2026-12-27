
const organismFiles = {
  // Extant organisms
  amborella: 'amborella',
  nymphaea: 'nymphaea',
  chloranthus: 'chloranthus',
  aristolochia: 'aristolochia',
  liriodendron: 'liriodendron',
  cinnamomum: 'cinnamomum',
  acorus: 'acorus',
  dioscorea: 'dioscorea',
  ananas: 'ananas',
  asparagus: 'asparagus',
  papaver: 'papaver',
  aquilegia: 'aquilegia',
  nelumbo: 'nelumbo',
  buxus: 'buxus',
  vitis: 'vitis',
  lindenbergia: 'lindenbergia',

  // Reconstructed ancestors
  anc_1: 'anc_1',
  anc_2: 'anc_2',
  anc_3: 'anc_3',
  anc_4: 'anc_4',
  anc_5: 'anc_5',
  anc_6: 'anc_6',
  anc_7: 'anc_7',
  anc_8: 'anc_8',
  anc_9: 'anc_9',
  anc_10: 'anc_10',
  anc_11: 'anc_11',
  anc_12: 'anc_12',
  anc_13: 'anc_13',
  anc_14: 'anc_14',
  anc_15: 'anc_15',
};

export function normalizeNodeName(name) {
  return name?.trim() ?? '';
}

export function getOrganismFilename(nodeName) {
  const normalizedName = normalizeNodeName(nodeName);

  return organismFiles[normalizedName] ?? null;
}

export default organismFiles;
