//! Shops of the level editor (docs/EDITOR-ROADMAP.md part 30): added items for sale (`le::Sale`) are the game's own
//! shop items (SPEC-0050 section 3: world items with flag byte 1, bought at the Buy prompt by `Play::buy`), and a
//! `le::Shop` box groups those in it with a price multiplier, a keeper and an open or shut state (this build's own).
use super::*;
use neopets_sim::level_edit::{self as le, Happening};

/// What the Buy prompt needs of an added item for sale.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct ForSale {
    /// The added item's id.
    pub id: u32,
    pub sale: le::Sale,
    /// The shop it stands in.
    pub shop: Option<u32>,
    /// Its price there.
    pub price: i16,
    /// Whether it can be bought now (its shop open and its keeper standing).
    pub open: bool,
}

impl Play {
    /// The shop of the current world an added item at `at` stands in (the lowest id when shops overlap).
    fn shop_at(&self, at: [f32; 3]) -> Option<(u32, &le::Shop)> {
        self.world.user_shops.iter().find(|(_, s)| s.contains(at)).map(|(id, s)| (*id, s))
    }

    /// Whether shop `id` of the current world can sell: not shut, and its keeper (if it has one) standing.
    pub(super) fn shop_open(&self, id: u32) -> bool {
        let Some(s) = self.world.user_shops.get(&id) else { return false };
        !self.world.shops_shut.contains(&id) && s.keeper.is_none_or(|k| self.added_standing(k).is_some())
    }

    /// The added item of the current world a pool item (by its token) is, if it is for sale.
    pub(super) fn for_sale(&self, token: u32) -> Option<ForSale> {
        let pack = self.world.pack;
        let (key, place) = self.added_here.iter().find_map(|(k, s)| match s {
            AddedState::Here(le::Thing::Item { .. }, h, place) if k.0 == pack && *h == u64::from(token) => Some((*k, *place)),
            _ => None,
        })?;
        let sale = self.world.added.get(&key.1)?.sale?;
        let shop = self.shop_at(place.at);
        Some(ForSale {
            id: key.1,
            sale,
            shop: shop.map(|(id, _)| id),
            price: shop.map_or(sale.price, |(_, s)| s.price(sale.price)),
            open: shop.is_none_or(|(id, _)| self.shop_open(id)),
        })
    }

    /// Whether an added item's stock is all bought in this saved game.
    pub(super) fn sold_out(&self, pack: u32, id: u32, sale: &le::Sale) -> bool {
        sale.stock.is_some_and(|n| self.progress.sold.get(&(self.memory_pack(pack), id)).copied().unwrap_or(0) >= n)
    }

    /// An added item was bought: its `bought` events, its stock counted down (gone once it is all bought), and every
    /// added item the purchase took off the counter (the game's take rule or its sold-out rule) kept from counting
    /// as picked up. `before`: the added items' tokens in the pool before the buy.
    pub(super) fn sold(&mut self, f: ForSale, token: u32, before: &[u32]) {
        let pack = self.world.pack;
        self.happened.push(Happening::Bought { item: f.id, shop: f.shop });
        if f.sale.stock.is_some() {
            let key = (self.memory_pack(pack), f.id);
            *self.progress.sold.entry(key).or_insert(0) += 1;
            if self.sold_out(pack, f.id, &f.sale) {
                if let Some(pool) = self.pools.get_mut(&pack) {
                    for s in pool.slots.iter_mut().filter(|s| s.is_some_and(|s| s.token == token)) {
                        *s = None;
                    }
                }
            }
        }
        let left: std::collections::HashSet<u32> = self.pools.get(&pack).map(|p| p.slots.iter().flatten().map(|s| s.token).collect()).unwrap_or_default();
        self.bought_tokens.extend(before.iter().filter(|t| !left.contains(t)).map(|&t| u64::from(t)));
    }

    /// The tokens of the current world's added items in its pool.
    pub(super) fn added_tokens(&self) -> Vec<u32> {
        let pack = self.world.pack;
        self.added_here
            .iter()
            .filter_map(|(k, s)| match s {
                AddedState::Here(le::Thing::Item { .. }, h, _) if k.0 == pack => u32::try_from(*h).ok(),
                _ => None,
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use neopets_sim::level_edit::{Place, Shop};

    #[test]
    fn a_shop_multiplies_its_prices_as_the_game_does() {
        let s = Shop { place: Place { size: [8.0, 4.0, 8.0], ..Place::default() }, times: 4.0, keeper: None, off: false };
        // SPEC-0050 section 5: the price times the factor, at most 32767; never-affordable stays so.
        assert_eq!(s.price(6500), 26000);
        assert_eq!(s.price(10000), 32767);
        assert_eq!(s.price(neopets_sim::level_edit::SALE_NEVER), neopets_sim::level_edit::SALE_NEVER);
        assert_eq!(Shop { times: 1.5, ..s.clone() }.price(25), 37);
        assert!(s.contains([3.9, 0.0, -3.9]) && !s.contains([4.1, 0.0, 0.0]) && !s.contains([0.0, 4.5, 0.0]));
    }
}
