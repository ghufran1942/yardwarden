# camera-tampering-features

Tampering types, reference models, background, edge and keypoint features. Locators: `sources/<ID>.md`.

## Requirement
- S1-R35: F27: Warn the user when a camera is covered, moved, out of focus, or offline.
- S1-R158: The platform compares each camera with a saved reference image and warns if the image is dark or covered, out of focus, or shows a different view.
- S1-R159: The platform uses separate reference images for day and night.
- S1-R160: If a camera moved, its zones are wrong, so the warning asks the user to check them.

## Terms and context
- S11-D01: Tampering: an unauthorized alteration in the viewpoint of a surveillance camera; natural causes include dust on the lens, loss of focus, image/video quality degradation and viewpoint shift; malicious examples include spray painting, blocking and/or changing the view of the camera.
- S11-D20: Natural tampering example: reflection of sunlight on to the camera lens; intentional tampering example: a covered lens.
- S11-D02: Camera tampering detection: techniques for automatically detecting tampering by analyzing the video.
- S11-C01: Example deployment sizes: a large university upwards of 1500 cameras; an international airport upwards of 3000 cameras; a large casino well over 5000 cameras.
- S11-R56: A large surveillance network demands rigorous maintenance through a continual review process; a manual review of thousands of cameras to ensure functionality is tedious and prone to human error.
- S11-X18: Captured videos are frequently used as forensic evidence, and a tampered camera could result in the loss of valuable evidence.
- S11-X01: High-level algorithms such as tracking, re-identification and motion prediction assume tamper-free video; tampered and poor quality video leads to erroneous results in them.
- S11-X02: Varying illumination (indoor lights switched on/off) and weather conditions often lead to high false alarm rates in tampering detection.
- S11-R01: Short-lived events, such as large objects that pass through the scene and block most of the camera view, are not considered tampering; an algorithm must be capable of distinguishing them from tampering, which can be short-lived or persistent.
- S11-R41: Camera tampering detection techniques should perform with an acceptable detection rate (no number is given).
- S11-X03: It is not always possible to acquire a large amount of training data for each camera scenario.
- S11-X04: Detection can be deployed on-board the camera computer, where compute resources are limited, or at the central location where videos are recorded/managed, where the algorithm may be required to process large amounts of video from multiple cameras.
- S11-X19: The complexity of the algorithms plays a critical role in the performance of the system.
- S11-D03: Covered tampering: the view of the camera is blocked, which results in an occluded image; causes include an intentional block, accumulation of dust on the lens, and partial occlusion from foliage growing in front of the camera.
- S11-D04: Defocussed tampering: the lens of the camera is not focused correctly, which results in a blurred video; causes include an intentional focus change and day/night autofocus cameras that fail to focus when switching between modes.
- S11-D05: Moved tampering: the viewing direction of the camera is altered, intentionally or naturally due to strong winds.
- S11-D06: Unified tampering detection: one algorithm detects the three types of tampering simultaneously; it has low complexity but cannot classify the tampering type.
- S11-D07: Independent tamper detection: one algorithm for each tampering type, which may share common preprocessing and training stages; the choice between unified and independent is driven by the application and the computational resources available.
- S11-D21: Camera tampering detection can be regarded as a sub-problem of video change detection, where the objective is to detect changes in the scene.
- S11-I01: Residual based structure for camera tampering detection: Image -> Feature Extraction and Reference Model; Distance Metric of the feature extraction output (+) and the reference model output (-) -> residual -> Decision Mechanism -> Output.
- S11-X20: Residual based detection assumes that certain features of the image (background, edges or interest points) remain consistent under normal operating conditions, even if only for a short period of time; alternatively, it is sufficient to model the change in the features under normal operating conditions.
- S11-F01: R = D(T(I_t), F(I_r)); R = residual; D = distance metric; T = feature extraction step; I_t = test image; F = reference model that predicts the reference features of normal operation; I_r = reference images that represent normal operating conditions
- S11-R02: The reference images (I_r) are often gradually replaced with test images (I_t) to enable an online learning system, for example to let the reference model adapt to naturally occurring illumination changes.
- S11-F02: T(I_t) = S(IP_2(IP_1(I_t))); F(I_r) = S(IP_2(IP_1((I_r))); T = feature extraction; F = reference model; S = statistical measure; IP_1, IP_2 = image processing algorithms applied in series; I_t = test image; I_r = reference image
- S11-D08: Full reference: the feature used is an image, and a pixel-wise comparison is conducted to assess the residual.
- S11-F03: R = ∩(E(I_t), E(I_r)); ∩ = the intersection; E(I) = edge detection operation that outputs edges as a binary image of input image I; I_t = test image; I_r = reference image; R = residual
- S11-R03: A decision mechanism for the full-reference residual of eq.3 is a threshold on the count of the residual edges.
- S11-D09: Reduced reference: a statistical or numerical quantity is computed from the image pixels, or a subset of them, to represent the image; the residual compares these features between test and reference images, with no pixel-wise comparison.
- S11-F04: R = \(ε(B(I_t)), ε(B(I_r))); \ = the difference; B(I) = the background of image I; ε(I) = the entropy of an image I; I_t = test image; I_r = reference image; R = residual
- S11-D10: No-reference: a technique that hypothesizes a reference model and does not need training data (normal images) to create one.
- S11-F05: R = sign(\(IP_b(I_t), x)); \ = the difference; IP_b = algorithm that counts the number of black pixels, output as a percentage; I_t = test image; x = minimum percentage (x%) of black pixels at which covered tampering is assumed to have occurred; sign = signum function that returns +1 for positive and -1 for negative numbers
- S11-X05: No-reference methods have lower computational overhead than full-reference methods but are difficult to model for the range of expected situations that lead to camera tampers; reduced-reference can be a feasible compromise.
- S11-X21: A study of the features under normal operating conditions is vital to understand the performance of the algorithms, because the features influence the false alarm rate.

## Features
- S11-D11: Background: the elements of the scene that do not undergo motion; its pixels do not change abruptly in appearance unless subjected to sudden global illumination changes.
- S11-R04: Methods used to compute the background: frame differencing model, mixture of Gaussians, and codebooks.
- S11-R05: Moved tampering is detected by a threshold on the residual of a pixel-wise comparison between two backgrounds separated by a time delay (Saglam et al. [17], [19]), or by a modified block matching (shift detection) algorithm with a threshold (Ellwart et al. [14]).
- S11-R42: Huang et al. [23] used the absolute difference between the time-delayed backgrounds to detect moved tampering and as an initial test for detecting covered tampering.
- S11-F06: E = - sum_k p_k . ln(p_k); E = entropy, a statistical measure of randomness in the image; p_k = the probability of pixel k in the image
- S11-R06: Covered tampering is detected by a threshold on the difference between the entropy of the reference background and the test background (Ellwart et al. [14], eq.4).
- S11-R07: Covering a camera results in the concentration of the histogram within a small range of intensity values (around the lower values for a covered lens); the count of the histogram values around the maximum, compared between reference background and test image, is used to detect covered tampering.
- S11-R43: Lin and Wu [13] extended the histogram analysis to detect defocussed and moved tampering.
- S11-F07: R = \(sum_{a=max(H(I))-K}^{max(H(I))+K} H_a(I), sum_{a=max(H(I))-K}^{max(H(I))+K} H_a(B)); \ = the difference; H(I) = the histogram of image I; max(H(I)) = the value of the histogram bin that has a maximum value; K = the neighborhood around the maximum bin over which histogram values are accumulated; B = the expected background for I; R = residual
- S11-R08: Codebook method (Tung et al. [21]): the length of an adaptive background codebook is the feature, and the difference in length between the background codebook and the test image codebook is used to compute a threshold.
- S11-D12: Edges: discontinuities in depth, surface orientations, material properties, and variation in scene illumination; they correspond to sharp intensity changes in an image.
- S11-X06: The assumption that scene illumination does not change could be detrimental to a tampering detection algorithm; an adaptive update scheme for the reference features compensates for illumination changes, and edges are more robust to global illumination changes than the background.
- S11-R09: Methods used to identify edges: pixel-wise gradient, Sobel and Prewitt filters, Canny edge detector (to reduce noisy edges), and a high pass filter in the frequency domain followed by an inverse transformation.
- S11-R57: Effect of tampering on edges: covered tampering could result in the disappearance of edges that are present in the reference image; a shift in the edges could correspond to moved tampering; defocussing decreases the sharpness of the image and degrades the edge content.
- S11-R10: Lin and Wu [13]: the count of the intersecting edges between the reference and test images (eq.3) is the residual, and it is thresholded to detect covered, defocussed and moved tampering.
- S11-R11: Moved tampering is detected by a threshold on the translation parameters of edges between the reference and test image, computed with a block matching algorithm; a large value indicates moved tampering ([26], [6]).
- S11-R58: Some methods compute the gradient magnitude at each pixel, which represents the strength of the edge, with a first-order or a second-order gradient in the horizontal and vertical direction.
- S11-R12: Defocussed tampering is detected from the difference between reference and test image of an edge feature: the sum or mean of gradient magnitudes, the gradient magnitude accumulated only at thresholded relevant edges (could be less noisy than the entire image), or the count of the number of edges.
- S11-R44: Mantini and Shah [5] applied a statistical filtering process on the computed feature values, to compensate for the noise from accumulating the gradient magnitude over the entire image.
- S11-R13: Defocussed tampering is detected in the frequency domain from the accumulated high-frequency content: the sum of the wavelet transform coefficients that correspond to high frequency (Saglam et al. [17], Aksay et al. [16]) or a discrete Fourier transform (Huang et al. [23], Guler et al. [19]).
- S11-R14: Covered tampering is detected by a threshold on the difference between the entropy of the edges of the reference and test image (Harasse et al. [26], Jimenez et al. [6]); entropy on edges could allow a more robust feature, while the sum and the mean could be more prone to noise.
- S11-R45: Modeling edge orientation could provide a more robust model towards illumination changes than just the edge magnitude [36].
- S11-R15: Edge orientation method (Ribnick et al. [32]): the residual is the sum of the absolute difference between the histograms of the orientation of the edge pixels of the reference and test image, and it is thresholded to detect tampering.
- S11-R16: Combined methods: high-frequency content of the background image as the reference for defocussed detection (Saglam et al. [17]); edge detection on the background image as the reference, with a threshold on the intersection with the test image, for unified detection (Lee et al. [33], [29]).
- S11-D13: Interest point: a point that has a mathematically well-founded definition, a well-defined position in image space, rich local information content in the surrounding, and stability under local and global perturbations in the image domain such as illumination/brightness variations.
- S11-R17: Interest points are extracted with Scale Invariant Feature Transform (SIFT) or with Speeded-Up Robust Feature (SURF), a computationally efficient version for computing SIFT; the difference in the counts between reference and test image can be the residual (Tsesmelis et al. [27]).
- S11-F08: F(I) = (1/n) sum_{i=0}^{n} sqrt(x_i^2 + y_i^2) abs(D(a_i)); F(I) = SIFT based image feature; n = the number of SIFT key-points from the input image; D(a) = the response value for the key points a; x and y = the vertical and horizontal coordinates of the key points
- S11-R18: The difference in the eq.8 descriptors between the reference and test image is the residual and is thresholded to detect covered and moved tampering.
- S11-R19: Homography method (Javadi et al. [41]): SIFT points are matched between the reference and test image to estimate the global motion, and the displacement obtained from the homography computation is the residual, which is thresholded to detect tampering.
- S11-R59: Convolutional Neural Networks (CNNs) have been trained to detect visibility loss [42] and color and intensity based abnormality [43].
- S11-R20: Deep learning method (Mantini and Shah [44]): a deconvolutional neural network learns the probability distribution of normal images and generates reference images; test and reference images are transformed to a new feature space and classified as tampered or normal; it detects covered, defocussed and moved tampering.

## Reference model and decision
- S11-D14: Reference model: generates the expected features under normal operating conditions, against which the features of the test image are compared to compute the residual.
- S11-R21: Reference images are usually taken by temporal constancy: frames from the immediate past are used as reference images and combined, for example by a moving average of the background or by accumulating edges over a set of frames, which lets the system adapt to naturally occurring illumination changes.
- S11-R46: Mantini and Shah [45] trained and extracted features from various scene classification neural networks, and used them to classify images under various tampering classes and the normal class.
- S11-X07: If images in the immediate past are tampered, a temporal-constancy reference model accumulates their features, drifts, fails to detect tampering, and falsely identifies normal frames as tampered.
- S11-R22: Selectivity: only frames identified as normal are included in the reference model, to avoid drift; the performance is then contingent on the ability of the system to detect tampering.
- S11-D15: Detection mechanism: takes as input a residual value and maps it to a decision that labels the image as tampered or normal.
- S11-X08: A thresholding mechanism has limitations and often requires parameter tuning to choose an appropriate threshold; a non-linear decision making capability may cope better with the complexity of observations from surveillance cameras.
- S11-R47: A linear decision boundary with a thresholding scheme has been the norm; some methods have proposed multiple thresholds [23], and Lee et al. [33] proposed an adaptive threshold, producing a non-linear boundary to cope with the complexity.
- S11-X16: The detection mechanism assumes that the value of the residual does not exceed the bounds defined by the threshold under normal operating conditions of the camera.
- S11-X22: The choice of the feature dictates the behavior of the residual: a global illumination change affects the background of the image more than the edges, so a residual computed from the background can vary largely compared to a residual computed from the edges.
- S11-F09: r_t^{b1} = sum_{(i,j) in I} (B_t(i,j) - I_t(i,j)); r_t^{b1} = residual at time t of feature b1, sum of foreground pixels; B_t = the background of the image I_t at time t; I_t = image at time t; (i,j) = pixel position
- S11-F10: r_t^{b2} = ε(B_t) - ε(I_t); r_t^{b2} = residual at time t of feature b2, difference in entropy of background and foreground; ε(B_t) = the entropy of the background B_t; ε(I_t) = the entropy of the image I_t at time t
- S11-F11: r_t^{b3} = sum_{(i,j) in I} (B_t(i,j) - B_{t-n}(i,j)); r_t^{b3} = residual at time t of feature b3, difference in time delayed backgrounds; B_t and B_{t-n} = the background of images at time t and t-n; n = a small predefined period of time; (i,j) = pixel position
- S11-R23: Tampering type that the prior method similar to each feature detects: b2 covered; b3 moved and covered; b4 covered; e2 defocussed; e4 defocussed and moved; k2 covered and moved; b1, e1 and k1 are baselines; no tampering type is given for e3.
- S11-R60: Quantity that is hypothesized to be modelable under normal operation, per feature: b1 number of foreground pixels; b2 difference in the entropy of the background and of the image; b3 change in the background between a small predefined period of time; b4 count of the pixels concentrated around the maximum in the histogram; e1 count of the edges; e2 sum of gradient magnitude; e4 location and count of edges; k1 count of keypoints; k2 key-point descriptor (eq.8); no separate hypothesis is given for e3.

## Residuals per feature
- S11-F12: r_t^{b4} = sum_{a=m_{I_t}-K}^{m_{I_t}+K} H_{B_t}(a) - sum_{a=m_{B_t}-K}^{m_{B_t}+K} H_{I_t}(a); r_t^{b4} = residual at time t of feature b4, difference in maximum values of the histogram; H_{I_t} and H_{B_t} = the histogram of the image and of the background at time t; m_{I_t} = argmax(H_{I_t}(h)); m_{B_t} = argmax(H_{B_t}(h)); K = a constant, value not given in the source
- S11-F13: Ē_t = α Ē_{t-1} + (1 - α) E_{t-1}; Ē_t = the reference edges at time t, a moving average of the edges from the previous frames; E_t = the edges at time t; α = moving average coefficient, value not given in the source
- S11-F14: r_t^{e1} = C(Ē_t) - C(E_t); r_t^{e1} = residual at time t of feature e1, difference in count of edges; C(Ē_t) and C(E_t) = the count of the number of edges in the reference and in the test image at time t; Ē_t from eq.13
- S11-F15: r_t^{e2} = sum_{(i,j) in I} (Ē_t(i,j) - E_t(i,j)); r_t^{e2} = residual at time t of feature e2, difference in gradient magnitude of edges; Ē_t = the reference edges obtained by accumulating the gradient magnitude over the previous frames using a moving average (eq.13); E_t = the gradient magnitude of the edge at time t; (i,j) = pixel position
- S11-D16: Feature e3, difference in gradient magnitude of strong edges: similar to e2, except that the gradient magnitude is thresholded to retain strong edges.
- S11-F16: r_t^{e4} = sum_{(i,j) in I} 1(Ē_t(i,j), E_t(i,j)); 1(a,b) = 1 if a = b, 0 otherwise; r_t^{e4} = residual at time t of feature e4, count of intersecting edges; Ē_t = the reference edges (eq.13); E_t = the edges at time t; Ē_t and E_t take binary values, the presence or absence of an edge; (i,j) = pixel position
- S11-F17: r_t^{k1} = C(K̄_t) - C(K_t); r_t^{k1} = residual at time t of feature k1, difference in count of keypoints; C(K̄_t) = the count of key-points in the reference (background image) at time t; C(K_t) = the count of key-points in the current image at time t
- S11-F18: r_t^{k1} = F(K̄_t) - F(K_t) (superscript printed as k_1; the equation is in the text for feature k2, difference in keypoint descriptors); F(K̄_t) and F(K_t) = the descriptor of eq.8 computed on the background and on the input image at time t
