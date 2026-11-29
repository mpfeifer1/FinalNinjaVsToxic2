package finalninja_fla
{
   import flash.display.MovieClip;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol215")]
   public dynamic class swdefend_30 extends MovieClip
   {
      
      public function swdefend_30()
      {
         super();
         addFrameScript(0,this.frame1);
      }
      
      internal function frame1() : *
      {
         NitromeGame.sound_manager.playSound("tang");
      }
   }
}

