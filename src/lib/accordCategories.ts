// Standard labels used when normalizing the Perfume Notes library.
const standardAccordCategories = new Set([
  'Aldehydic', 'Ambery', 'Animalic', 'Aquatic', 'Aromatic', 'Balsamic', 'Beverages',
  'Boozy', 'Chypre', 'Citrus', 'Earthy', 'Floral', 'Fougère', 'Fresh', 'Fruity',
  'Gourmand', 'Green', 'Lactonic', 'Leathery', 'Metallic', 'Mineral', 'Mossy',
  'Musky', 'Nutty', 'Ozonic', 'Powdery', 'Resinous', 'Salty', 'Smoky', 'Spicy',
  'Tea', 'Textile', 'Tobacco notes', 'Vanillic', 'White Floral', 'Woody'
]);

export function needsAccordNormalization(categories: readonly string[]): boolean {
  return categories.length === 0 || categories.some((category) => !standardAccordCategories.has(category));
}
