use candle_core::{Result, Tensor};
use candle_nn::{Linear, Module, VarBuilder};

#[derive(Debug, Clone)]
pub struct DQN {
    layer1: Linear,
    layer2: Linear,
    output: Linear,
}

impl DQN {
    pub fn new(vb: VarBuilder) -> Result<Self> {
        let layer1 = candle_nn::linear(4, 32, vb.pp("layer1"))?;
        let layer2 = candle_nn::linear(32, 32, vb.pp("layer2"))?;
        let output = candle_nn::linear(32, 2, vb.pp("output"))?;

        Ok(Self {
            layer1,
            layer2,
            output,
        })
    }
}

impl Module for DQN {
    fn forward(&self, xs: &Tensor) -> Result<Tensor> {
        let x = self.layer1.forward(xs)?.relu()?;
        let x = self.layer2.forward(&x)?.relu()?;
        self.output.forward(&x)
    }
}