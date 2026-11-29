package finalninja_fla
{
   import flash.display.MovieClip;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol2004")]
   public dynamic class loading_black_533 extends MovieClip
   {
      
      public var loading_text:MovieClip;
      
      public function loading_black_533()
      {
         super();
         addFrameScript(0,this.frame1,9,this.frame10);
      }
      
      internal function frame10() : *
      {
         NitromeGame.timeline.gotoAndStop("view_scores");
      }
      
      internal function frame1() : *
      {
         stop();
      }
   }
}

