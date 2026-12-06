"""Export a Hugging Face sequence-classification checkpoint to ONNX.

This exists because the Chinese sentiment checkpoint ships PyTorch weights only;
there is no published ONNX graph. The exported file must produce the same logits
as the source model, which is checked here rather than assumed.

Usage:
    python export-sentiment-onnx.py <repo> <out.onnx> [--opset N] [--quantize <out.int8.onnx>]

`--quantize` runs onnxruntime's dynamic int8 pass and then checks that the
quantised model still agrees with the full-precision one on every sample; it
prints the resulting digest. The worker pins a digest, so an export that
disagrees must not be installed. The raw Chinese export is 409 MB and quantises
to 103 MB, which is the difference between a usable download and an unreasonable
one.

Two properties matter for the Rust worker that consumes the output:

  * The graph takes `input_ids` and `attention_mask` only. BERT-family models
    accept an optional `token_type_ids`, but the worker passes two tensors, so
    the export binds the two-input signature and the model supplies zeros
    internally. Exporting three inputs would produce a file the worker cannot
    run.
  * Output is named `logits` with shape [batch, num_labels]. The worker reads
    that name explicitly.

The verification step compares ONNX Runtime output against the PyTorch model on
several inputs. A tolerance is used rather than exact equality because floating
point summation order differs between runtimes.
"""

import hashlib
import sys
import argparse
from pathlib import Path

import numpy as np
import torch
from transformers import AutoModelForSequenceClassification, AutoTokenizer


class Wrapper(torch.nn.Module):
    """Two-input adapter over a BERT-family classifier.

    `token_type_ids` is optional in the source model; passing zeros explicitly
    makes the exported graph's signature match what the worker sends.
    """

    def __init__(self, model):
        super().__init__()
        self.model = model

    def forward(self, input_ids, attention_mask):
        return self.model(
            input_ids=input_ids,
            attention_mask=attention_mask,
            token_type_ids=torch.zeros_like(input_ids),
        ).logits


SAMPLE_TEXTS = [
    "公司业绩超预期，营收大幅增长",
    "公司发布盈利预警，预计亏损扩大",
    "公司于周二发布了季度报告",
    "宁德时代宣布扩产计划，机构上调目标价",
    "监管处罚落地，股价承压下挫",
]


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("repo")
    parser.add_argument("out")
    parser.add_argument("--opset", type=int, default=17)
    parser.add_argument(
        "--quantize",
        metavar="PATH",
        help="also write an int8-quantised copy to PATH and verify it",
    )
    args = parser.parse_args()

    tokenizer = AutoTokenizer.from_pretrained(args.repo)
    model = AutoModelForSequenceClassification.from_pretrained(args.repo).eval()
    wrapper = Wrapper(model).eval()

    print(f"labels (id2label): {model.config.id2label}")

    enc = tokenizer(SAMPLE_TEXTS, return_tensors="pt", padding=True, truncation=True)
    input_ids = enc["input_ids"]
    attention_mask = enc["attention_mask"]

    with torch.no_grad():
        reference = wrapper(input_ids, attention_mask).numpy()

    torch.onnx.export(
        wrapper,
        (input_ids, attention_mask),
        args.out,
        input_names=["input_ids", "attention_mask"],
        output_names=["logits"],
        dynamic_axes={
            "input_ids": {0: "batch", 1: "sequence"},
            "attention_mask": {0: "batch", 1: "sequence"},
            "logits": {0: "batch"},
        },
        opset_version=args.opset,
        do_constant_folding=True,
        dynamo=False,
    )
    print(f"exported -> {args.out}")

    # Verify against the source model. If these disagree, the file is useless
    # no matter how cleanly it exported.
    import onnxruntime as ort

    session = ort.InferenceSession(args.out, providers=["CPUExecutionProvider"])
    got = session.run(
        None,
        {
            "input_ids": input_ids.numpy().astype(np.int64),
            "attention_mask": attention_mask.numpy().astype(np.int64),
        },
    )[0]

    max_diff = float(np.max(np.abs(reference - got)))
    print(f"inputs: {[i.name for i in session.get_inputs()]}")
    print(f"outputs: {[o.name for o in session.get_outputs()]}")
    print(f"logits shape: {got.shape}")
    print(f"max abs diff vs PyTorch: {max_diff:.6e}")

    if max_diff > 1e-4:
        print("FAIL: exported graph does not match the source model")
        return 1

    # Also confirm the per-row argmax agrees, which is what the product uses.
    ref_labels = reference.argmax(axis=1)
    got_labels = got.argmax(axis=1)
    if not np.array_equal(ref_labels, got_labels):
        print(f"FAIL: argmax differs: {ref_labels} vs {got_labels}")
        return 1
    print(f"argmax agreement on {len(SAMPLE_TEXTS)} samples: {ref_labels.tolist()}")

    if args.quantize:
        from onnxruntime.quantization import QuantType, quantize_dynamic

        quantize_dynamic(args.out, args.quantize, weight_type=QuantType.QInt8)
        print(f"quantised -> {args.quantize}")

        q_session = ort.InferenceSession(
            args.quantize, providers=["CPUExecutionProvider"]
        )
        q_got = q_session.run(
            None,
            {
                "input_ids": input_ids.numpy().astype(np.int64),
                "attention_mask": attention_mask.numpy().astype(np.int64),
            },
        )[0]

        # Labels are what the product stores; logits only need to keep the same
        # ordering. A quantised model that flips a class is not usable here.
        q_labels = q_got.argmax(axis=1)
        if not np.array_equal(ref_labels, q_labels):
            print(f"FAIL: quantised argmax differs: {ref_labels} vs {q_labels}")
            return 1
        print(f"quantised argmax agreement: {q_labels.tolist()}")
        print(
            "quantised max abs logit deviation: "
            f"{float(np.max(np.abs(reference - q_got))):.3f} (labels agree)"
        )

        digest = hashlib.sha256(Path(args.quantize).read_bytes()).hexdigest()
        print(f"quantised sha256: {digest}")
        print("Pin that digest in crates/agent-worker/src/model_manifest.rs")

    return 0


if __name__ == "__main__":
    sys.exit(main())
