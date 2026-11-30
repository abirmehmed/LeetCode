struct Cashier {
    n: i32,
    discount: i32,
    count: i32,
    price: Vec<i32>,
}

impl Cashier {

    fn new(n: i32, discount: i32, products: Vec<i32>, prices: Vec<i32>) -> Self {
        let mut price = vec![0; 201];
        for i in 0..products.len() {
            price[products[i] as usize] = prices[i];
        }
        Cashier { n, discount, count: 0, price }
    }

    fn get_bill(&mut self, product: Vec<i32>, amount: Vec<i32>) -> f64 {
        self.count += 1;
        let mut bill: i64 = 0;
        for i in 0..product.len() {
            bill += self.price[product[i] as usize] as i64 * amount[i] as i64;
        }
        let mut res = bill as f64;
        if self.count % self.n == 0 {
            res = res * (100 - self.discount) as f64 / 100.0;
        }
        res
    }
}